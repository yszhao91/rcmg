//! 布尔面片选择结果的最小 B-Rep 抽取与闭壳重建。

mod copied;
mod diagnostic;
mod error;
mod sewing;
pub use copied::CopiedBooleanElements;
pub use error::*;

pub use diagnostic::NonOrientableFragmentStep;

extern crate alloc;

use alloc::{vec, vec::Vec};
use copied::copy_edge;
use rcmg_topo::{
    BRepPCurve, BRepTopology, EdgeId, FaceId, FaceOrientation, LoopId, OrientedEdge,
    ParametricCurve2D, ShellId, VertexId,
};

use crate::{
    BooleanFragmentDecision, ClassifiedBooleanFragment, exact_brep_sewing::ExactBRepSewingError,
    exact_fragment_connectivity::closed_face_components,
};

/// 从布尔面片重建出的独立闭壳集合。
#[derive(Debug, Clone)]
pub struct RebuiltBooleanShells {
    /// 仅包含被保留拓扑元素的新 B-Rep。
    pub topology: BRepTopology,
    /// 每个边连通闭壳的 ID。
    pub shell_ids: Vec<ShellId>,
    /// 来源面到结果面的稳定映射。
    pub face_map: Vec<(FaceId, FaceId)>,
    /// 原复制路径的元素映射；尚未证明与最初操作数整行不变。
    pub copied: CopiedBooleanElements,
}

#[derive(Debug, Clone)]
struct PendingPCurve {
    loop_id: LoopId,
    edge_index: usize,
    edge_id: EdgeId,
    curve: ParametricCurve2D,
    parameter_range: (f32, f32),
}

/// 抽取被保留面片，压缩全部拓扑元素，并按共享边连通性重建闭壳。
pub fn rebuild_boolean_fragment_shells(
    source: &BRepTopology,
    selections: &[ClassifiedBooleanFragment],
    tolerance: f32,
) -> Result<RebuiltBooleanShells, FragmentRebuildError> {
    if source.validate().is_err() || !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(FragmentRebuildError::InvalidSourceTopology);
    }
    validate_selections(source, selections)?;
    let mut result = BRepTopology::new();
    let mut vertex_map = vec![None; source.vertices.len()];
    let mut edge_map = vec![None; source.edges.len()];
    let mut face_map = Vec::new();
    let mut loop_map = Vec::new();

    for selection in selections {
        if selection.decision == BooleanFragmentDecision::Discard {
            continue;
        }
        let reverse = selection.decision == BooleanFragmentDecision::KeepReversed;
        let source_face = &source.faces[selection.face_id.0];
        let mut source_loops = Vec::with_capacity(1 + source_face.inner_loops.len());
        source_loops.push(source_face.outer_loop);
        source_loops.extend_from_slice(&source_face.inner_loops);
        let mut new_loops = Vec::with_capacity(source_loops.len());
        let mut pending = Vec::new();
        for old_loop_id in source_loops {
            let old_loop = &source.loops[old_loop_id.0];
            let new_loop_id = result.add_loop(old_loop.is_outer);
            loop_map.push((old_loop_id, new_loop_id));
            for position in 0..old_loop.edges.len() {
                let old_index = position;
                let old_use = &old_loop.edges[old_index];
                let new_edge_id = copy_edge(
                    source,
                    &mut result,
                    old_use.edge_id,
                    &mut vertex_map,
                    &mut edge_map,
                );
                result.loops[new_loop_id.0].edges.push(OrientedEdge {
                    edge_id: new_edge_id,
                    orientation: old_use.orientation,
                });
                let pcurve = source
                    .pcurve(selection.face_id, old_loop_id, old_index)
                    .ok_or(FragmentRebuildError::MissingPCurve {
                        face_id: selection.face_id,
                        loop_id: old_loop_id,
                        edge_index: old_index,
                    })?;
                pending.push(PendingPCurve {
                    loop_id: new_loop_id,
                    edge_index: position,
                    edge_id: new_edge_id,
                    curve: pcurve.curve.clone(),
                    parameter_range: pcurve.parameter_range,
                });
            }
            new_loops.push(new_loop_id);
        }
        let new_face_id = result.add_face(source_face.surface.clone(), new_loops[0]);
        result.faces[new_face_id.0].inner_loops = new_loops[1..].to_vec();
        result.faces[new_face_id.0].orientation = if reverse {
            reverse_face_orientation(source_face.orientation)
        } else {
            source_face.orientation
        };
        for pcurve in pending {
            result.add_pcurve(BRepPCurve {
                face_id: new_face_id,
                loop_id: pcurve.loop_id,
                edge_index: pcurve.edge_index,
                edge_id: pcurve.edge_id,
                curve: pcurve.curve,
                parameter_range: pcurve.parameter_range,
            });
        }
        face_map.push((selection.face_id, new_face_id));
    }
    if result.faces.is_empty() {
        return Err(FragmentRebuildError::EmptyResult);
    }
    let copied = CopiedBooleanElements {
        vertices: vertex_map
            .iter()
            .enumerate()
            .filter_map(|(old, new)| new.map(|new| (VertexId(old), new)))
            .collect(),
        edges: edge_map
            .iter()
            .enumerate()
            .filter_map(|(old, new)| new.map(|new| (EdgeId(old), new)))
            .collect(),
        loops: loop_map,
    };
    let components = match closed_face_components(&result) {
        Ok(components) => components,
        Err(
            FragmentRebuildError::OpenOrNonManifoldEdge(_)
            | FragmentRebuildError::InconsistentEdgeOrientation(_),
        ) => {
            return sewing::sew_fragment_shells(
                result, face_map, copied, selections, source, tolerance,
            );
        }
        Err(error) => return Err(error),
    };
    let mut shell_ids = Vec::with_capacity(components.len());
    for faces in components {
        let shell_id = result.add_shell(true);
        result.shells[shell_id.0].faces = faces;
        shell_ids.push(shell_id);
    }
    if result.validate().is_err() {
        return Err(FragmentRebuildError::InvalidResultTopology);
    }
    Ok(RebuiltBooleanShells {
        topology: result,
        shell_ids,
        face_map,
        copied,
    })
}

fn validate_selections(
    source: &BRepTopology,
    selections: &[ClassifiedBooleanFragment],
) -> Result<(), FragmentRebuildError> {
    for (index, selection) in selections.iter().enumerate() {
        if source.faces.get(selection.face_id.0).is_none() {
            return Err(FragmentRebuildError::InvalidFace(selection.face_id));
        }
        if selections[..index]
            .iter()
            .any(|other| other.face_id == selection.face_id)
        {
            return Err(FragmentRebuildError::DuplicateFace(selection.face_id));
        }
    }
    Ok(())
}

const fn reverse_face_orientation(orientation: FaceOrientation) -> FaceOrientation {
    match orientation {
        FaceOrientation::Forward => FaceOrientation::Reversed,
        FaceOrientation::Reversed => FaceOrientation::Forward,
    }
}
