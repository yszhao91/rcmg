//! 布尔片段严格抽取失败后的中央 B-Rep 缝合恢复。

use alloc::{vec, vec::Vec};
use rcmg_topo::{BRepTopology, EdgeOrientation, FaceId};

use super::{
    FragmentRebuildError, NonManifoldFragmentUse, NonOrientableFragmentStep, RebuiltBooleanShells,
};
use crate::ClassifiedBooleanFragment;
use crate::exact_brep_sewing::{
    BRepSewingElement, ExactBRepSewingError, ExactBRepSewingInput, ExactBRepSewingOptions,
    sew_brep_faces,
};

/// 对参数域命名不同但几何重合的布尔交边执行统一精确缝合。
pub(super) fn sew_fragment_shells(
    topology: BRepTopology,
    face_map: Vec<(FaceId, FaceId)>,
    copied: super::CopiedBooleanElements,
    selections: &[ClassifiedBooleanFragment],
    source_topology: &BRepTopology,
    tolerance: f32,
) -> Result<RebuiltBooleanShells, FragmentRebuildError> {
    let faces = (0..topology.faces.len()).map(FaceId).collect::<Vec<_>>();
    let sewn = sew_brep_faces(
        &[ExactBRepSewingInput {
            source_name: "boolean-fragment",
            topology: &topology,
            faces,
        }],
        ExactBRepSewingOptions {
            tolerance,
            require_closed: true,
            create_solids: false,
        },
    )
    .map_err(|error| match error {
        ExactBRepSewingError::NonManifoldEdge { edge, uses } => {
            let uses = uses
                .into_iter()
                .filter_map(|usage| {
                    let temporary_face = FaceId(usage.face);
                    let source_face = face_map.iter().find_map(|(source, temporary)| {
                        (*temporary == temporary_face).then_some(*source)
                    })?;
                    let decision = selections.iter().find_map(|selection| {
                        (selection.face_id == source_face).then_some(selection.decision)
                    })?;
                    let surface = topology
                        .faces
                        .get(temporary_face.0)
                        .map(|face| alloc::format!("{:?}", face.surface))?;
                    let face = topology.faces.get(temporary_face.0)?;
                    let outer = topology.loops.get(face.outer_loop.0)?;
                    let outer_boundary = outer
                        .edges
                        .iter()
                        .filter_map(|occurrence| {
                            let edge = topology.edges.get(occurrence.edge_id.0)?;
                            let vertex = match occurrence.orientation {
                                EdgeOrientation::Forward => edge.start_vertex,
                                EdgeOrientation::Reversed => edge.end_vertex,
                            };
                            topology
                                .vertices
                                .get(vertex.0)
                                .map(|vertex| alloc::format!("{:?}", vertex.point))
                        })
                        .collect();
                    Some(NonManifoldFragmentUse {
                        temporary_face,
                        source_face,
                        decision,
                        surface,
                        face_orientation: face.orientation,
                        outer_boundary,
                        forward: usage.forward,
                    })
                })
                .collect();
            FragmentRebuildError::NonManifoldSelection { edge, uses }
        }
        ExactBRepSewingError::NonOrientableShell { edge, cycle, .. } => {
            let cycle = cycle
                .into_iter()
                .map(|step| {
                    let first_temporary_face = FaceId(step.first_face);
                    let second_temporary_face = FaceId(step.second_face);
                    let first_source_face = source_face(&face_map, first_temporary_face)?;
                    let second_source_face = source_face(&face_map, second_temporary_face)?;
                    Some(NonOrientableFragmentStep {
                        edge: step.edge,
                        first_temporary_face,
                        first_source_face,
                        first_decision: decision(selections, first_source_face)?,
                        first_surface: alloc::format!(
                            "{:?}",
                            topology.faces.get(first_temporary_face.0)?.surface
                        ),
                        first_orientation: topology.faces.get(first_temporary_face.0)?.orientation,
                        second_temporary_face,
                        second_source_face,
                        second_decision: decision(selections, second_source_face)?,
                        second_surface: alloc::format!(
                            "{:?}",
                            topology.faces.get(second_temporary_face.0)?.surface
                        ),
                        second_orientation: topology
                            .faces
                            .get(second_temporary_face.0)?
                            .orientation,
                        requires_flip: step.requires_flip,
                        first_forward: step.first_forward,
                        second_forward: step.second_forward,
                        edge_anchor: step.edge_anchor,
                    })
                })
                .collect::<Option<Vec<_>>>();
            cycle.map_or(FragmentRebuildError::InvalidResultTopology, |cycle| {
                FragmentRebuildError::NonOrientableSelection { edge, cycle }
            })
        }
        ExactBRepSewingError::OpenShell {
            first_edge,
            boundary_edge_count,
            boundary_edges,
        } => {
            super::diagnostic::trace_open_boundary_selections(
                source_topology,
                &face_map,
                selections,
                &boundary_edges,
                tolerance,
            );
            FragmentRebuildError::Sewing(ExactBRepSewingError::OpenShell {
                first_edge,
                boundary_edge_count,
                boundary_edges,
            })
        }
        error => FragmentRebuildError::Sewing(error),
    })?;
    let mut sewn_faces = vec![None; topology.faces.len()];
    for provenance in &sewn.provenance {
        if provenance.role != "sewn_face" {
            continue;
        }
        let Some(source_face) = provenance
            .source_name
            .strip_prefix("boolean-fragment/face/")
            .and_then(|value| value.parse::<usize>().ok())
        else {
            continue;
        };
        if let BRepSewingElement::Face(result_face) = provenance.element
            && let Some(slot) = sewn_faces.get_mut(source_face)
        {
            *slot = Some(result_face);
        }
    }
    let face_map = face_map
        .into_iter()
        .map(|(source, temporary)| {
            sewn_faces
                .get(temporary.0)
                .and_then(|value| *value)
                .map(|result| (source, result))
                .ok_or(FragmentRebuildError::InvalidResultTopology)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let shell_ids = sewn.shells.iter().map(|shell| shell.shell).collect();
    let input_map = sewn
        .input_maps
        .first()
        .ok_or(FragmentRebuildError::InvalidResultTopology)?;
    let copied = copied.sewn(input_map);
    Ok(RebuiltBooleanShells {
        topology: sewn.topology,
        shell_ids,
        face_map,
        copied,
    })
}

fn source_face(face_map: &[(FaceId, FaceId)], temporary: FaceId) -> Option<FaceId> {
    face_map
        .iter()
        .find_map(|(source, candidate)| (*candidate == temporary).then_some(*source))
}

fn decision(
    selections: &[ClassifiedBooleanFragment],
    source: FaceId,
) -> Option<crate::BooleanFragmentDecision> {
    selections
        .iter()
        .find_map(|selection| (selection.face_id == source).then_some(selection.decision))
}
