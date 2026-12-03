//! 角补片事务结果与子形演化的统一装配。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_topo::{BRepTopology, EdgeId, FaceId};

use crate::{
    ExactFeatureError, ExactFeatureKernelResult, ExactResolvedSubshape, ExactSubshapeEvolution,
    ExactSubshapeReference,
};

use super::super::kernel_display;

pub(super) struct PatchResultAssembly<'a> {
    pub(super) input: &'a BRepTopology,
    pub(super) topology: BRepTopology,
    pub(super) deleted: &'a [ExactSubshapeReference],
    pub(super) affected_faces: Vec<FaceId>,
    pub(super) modified_edges: Vec<EdgeId>,
    pub(super) generated_shapes: Vec<ExactResolvedSubshape>,
    pub(super) tolerance: f32,
}

pub(super) fn finalize_patch_result(
    mut assembly: PatchResultAssembly<'_>,
) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
    assembly.topology.validate().map_err(|error| {
        kernel_display(
            "FILLET_CORNER_RESULT_TOPOLOGY",
            format_args!("角补片提交前基础拓扑无效: {error:?}"),
        )
    })?;
    assembly.affected_faces.sort_by_key(|face| face.0);
    assembly.affected_faces.dedup();
    assembly.modified_edges.sort_by_key(|edge| edge.0);
    assembly.modified_edges.dedup();

    let mut modified = assembly
        .affected_faces
        .into_iter()
        .map(|face| {
            Ok(ExactSubshapeEvolution {
                source: ExactSubshapeReference::face(assembly.input, face, assembly.tolerance)
                    .map_err(|error| {
                        kernel_display(
                            "FILLET_CORNER_HISTORY_SOURCE_FACE",
                            format_args!("源面 {face:?} 无法建立稳定引用: {error}"),
                        )
                    })?,
                results: vec![
                    ExactSubshapeReference::face(&assembly.topology, face, assembly.tolerance)
                        .map_err(|error| {
                            kernel_display(
                                "FILLET_CORNER_HISTORY_RESULT_FACE",
                                format_args!("结果面 {face:?} 无法建立稳定引用: {error}"),
                            )
                        })?,
                ],
            })
        })
        .collect::<Result<Vec<_>, ExactFeatureError>>()?;
    modified.extend(
        assembly
            .modified_edges
            .into_iter()
            .map(|edge| {
                Ok(ExactSubshapeEvolution {
                    source: ExactSubshapeReference::edge(assembly.input, edge, assembly.tolerance)
                        .map_err(|error| {
                            kernel_display(
                                "FILLET_CORNER_HISTORY_SOURCE_EDGE",
                                format_args!("源边 {edge:?} 无法建立稳定引用: {error}"),
                            )
                        })?,
                    results: vec![
                        ExactSubshapeReference::edge(&assembly.topology, edge, assembly.tolerance)
                            .map_err(|error| {
                                kernel_display(
                                    "FILLET_CORNER_HISTORY_RESULT_EDGE",
                                    format_args!("结果边 {edge:?} 无法建立稳定引用: {error}"),
                                )
                            })?,
                    ],
                })
            })
            .collect::<Result<Vec<_>, ExactFeatureError>>()?,
    );
    let generated = assembly
        .generated_shapes
        .into_iter()
        .map(|shape| match shape {
            ExactResolvedSubshape::Face(face) => {
                ExactSubshapeReference::face(&assembly.topology, face, assembly.tolerance)
            }
            ExactResolvedSubshape::Edge(edge) => {
                ExactSubshapeReference::edge(&assembly.topology, edge, assembly.tolerance)
            }
            ExactResolvedSubshape::Vertex(_) => unreachable!(),
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            kernel_display(
                "FILLET_CORNER_HISTORY_GENERATED",
                format_args!("生成子形无法建立稳定引用: {error}"),
            )
        })?;
    Ok(ExactFeatureKernelResult {
        topology: assembly.topology,
        modified,
        generated,
        deleted: assembly.deleted.to_vec(),
        diagnostics: Vec::new(),
        audit: None,
    })
}
