use alloc::{vec, vec::Vec};

use rcmg_topo::{BRepTopology, FaceId};

use crate::MaterializedOperandIntersections;

use super::ExactBRepPlaneSplitError;

pub(super) fn solid_faces(
    topology: &BRepTopology,
) -> Result<Vec<FaceId>, ExactBRepPlaneSplitError> {
    let solid = topology
        .solids
        .first()
        .ok_or(ExactBRepPlaneSplitError::InvalidInput)?;
    let mut result = topology.shells[solid.outer_shell.0].faces.clone();
    for shell in &solid.inner_shells {
        result.extend_from_slice(&topology.shells[shell.0].faces);
    }
    Ok(result)
}

pub(super) fn leaf_faces(
    source: &[FaceId],
    materialization: &MaterializedOperandIntersections,
) -> Vec<FaceId> {
    source
        .iter()
        .flat_map(|face| {
            materialization
                .lineages
                .iter()
                .find(|lineage| lineage.source_face.face_id == *face)
                .map_or_else(|| vec![*face], |lineage| lineage.descendants().to_vec())
        })
        .collect()
}

pub(super) fn compose_face_map(
    source: &[FaceId],
    materialization: &MaterializedOperandIntersections,
    appended_faces: &[FaceId],
    rebuilt: &[(FaceId, FaceId)],
) -> Vec<(FaceId, FaceId)> {
    let mut result = Vec::new();
    for original in source {
        for leaf in leaf_faces(&[*original], materialization) {
            let combined = appended_faces[leaf.0];
            result.extend(
                rebuilt
                    .iter()
                    .filter_map(|(from, to)| (*from == combined).then_some((*original, *to))),
            );
        }
    }
    result
}
