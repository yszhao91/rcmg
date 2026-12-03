use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId, PCurveDomainOptions};

use crate::{
    BooleanFragmentDecision, ClassifiedBooleanFragment, ExactShellClassifierOptions,
    ExactShellPointLocation, MaterializedOperandIntersections, PreparedAnalyticShell,
    probe_analytic_face,
};

use super::{ExactBRepPlaneSplitError, ExactBRepPlaneSplitOptions};

pub(super) fn material_cap_faces(
    plane: &BRepTopology,
    candidates: &[FaceId],
    materialization: &MaterializedOperandIntersections,
    shells: &[PreparedAnalyticShell],
    domain: PCurveDomainOptions,
) -> Result<Vec<FaceId>, ExactBRepPlaneSplitError> {
    let intersection_edges = materialization
        .edges
        .iter()
        .map(|item| item.brep_edge)
        .collect::<Vec<_>>();
    let mut result = Vec::new();
    for face_id in candidates {
        let face = &plane.faces[face_id.0];
        let boundary = &plane.loops[face.outer_loop.0];
        if boundary.edges.is_empty()
            || boundary
                .edges
                .iter()
                .any(|edge| !intersection_edges.contains(&edge.edge_id))
        {
            continue;
        }
        let probe = probe_analytic_face(plane, *face_id, domain)
            .map_err(|error| ExactBRepPlaneSplitError::Probe(*face_id, error))?;
        if point_in_material(shells, probe.point)? {
            result.push(*face_id);
        }
    }
    Ok(result)
}

pub(super) fn classify_target_fragments(
    topology: &BRepTopology,
    faces: &[FaceId],
    origin: XYZ<f32>,
    normal: XYZ<f32>,
    options: ExactBRepPlaneSplitOptions,
) -> Result<Vec<ClassifiedBooleanFragment>, ExactBRepPlaneSplitError> {
    faces
        .iter()
        .map(|face_id| {
            let probe = probe_analytic_face(topology, *face_id, options.fragment_domain)
                .map_err(|error| ExactBRepPlaneSplitError::Probe(*face_id, error))?;
            let signed = (probe.point - origin).dot(normal);
            let keep = if options.keep_positive {
                signed >= -options.geometric_tolerance
            } else {
                signed <= options.geometric_tolerance
            };
            Ok(ClassifiedBooleanFragment {
                face_id: *face_id,
                decision: if keep {
                    BooleanFragmentDecision::Keep
                } else {
                    BooleanFragmentDecision::Discard
                },
            })
        })
        .collect()
}

pub(super) fn prepare_material_shells(
    topology: &BRepTopology,
    options: ExactShellClassifierOptions,
) -> Result<Vec<PreparedAnalyticShell>, ExactBRepPlaneSplitError> {
    let solid = &topology.solids[0];
    core::iter::once(solid.outer_shell)
        .chain(solid.inner_shells.iter().copied())
        .map(|shell| {
            PreparedAnalyticShell::from_topology(topology, shell, options)
                .map_err(ExactBRepPlaneSplitError::ShellClassification)
        })
        .collect()
}

fn point_in_material(
    shells: &[PreparedAnalyticShell],
    point: XYZ<f32>,
) -> Result<bool, ExactBRepPlaneSplitError> {
    let outer = shells[0]
        .classify_point(point)
        .map_err(ExactBRepPlaneSplitError::ShellClassification)?;
    if outer != ExactShellPointLocation::Inside {
        return Ok(false);
    }
    for shell in shells.iter().skip(1) {
        let location = shell
            .classify_point(point)
            .map_err(ExactBRepPlaneSplitError::ShellClassification)?;
        if location == ExactShellPointLocation::Inside {
            return Ok(false);
        }
    }
    Ok(true)
}
