//! 本次完整圆cap推拉的generated分隔环规整；原Boolean先执行，不重建或绕过求交。
use super::*;
use crate::ExactExtrudeResult;
use crate::api::kernel::boolean::{ExactBrepBooleanResult, ExactBrepFaceSource};
use rcmg_topo::{BRepPCurve, BRepTopology, FaceId};
mod admission;
mod parameters;
mod support;

pub(super) struct Request<'a> {
    pub source: &'a DirectBodySource,
    pub target: &'a BRepTopology,
    pub selected: FaceId,
    pub prepared: &'a profile::PreparedFace,
    pub tool: &'a ExactExtrudeResult,
    pub protected: &'a [String],
    pub distance: f32,
}
struct Plan {
    keep: FaceId,
    retire: FaceId,
    old_side: usize,
    occurrences: Vec<rcmg_topo::BRepBoundaryOccurrence>,
    pcurves: Vec<rcmg_topo::ParametricCurve2D>,
}
pub(super) fn run(
    mut result: ExactBrepBooleanResult,
    request: Request<'_>,
) -> Result<(ExactBrepBooleanResult, Option<usize>), Error> {
    let Some(plan) = admission::prepare(&result, &request)? else {
        return Ok((result, None));
    };
    let t = &mut result.topology;
    t.pcurves.retain(|row| row.face_id != plan.keep);
    let ring = t.add_loop(true);
    let reverse = t.faces[plan.keep.0].orientation == rcmg_topo::FaceOrientation::Reversed;
    let mut rows = plan
        .occurrences
        .into_iter()
        .zip(plan.pcurves)
        .collect::<Vec<_>>();
    if reverse {
        rows.reverse();
        for (row, _) in &mut rows {
            row.edge.orientation = match row.edge.orientation {
                rcmg_topo::EdgeOrientation::Forward => rcmg_topo::EdgeOrientation::Reversed,
                rcmg_topo::EdgeOrientation::Reversed => rcmg_topo::EdgeOrientation::Forward,
            };
        }
    }
    for (edge_index, (row, curve)) in rows.into_iter().enumerate() {
        t.loops[ring.0].add_edge(row.edge);
        t.add_pcurve(BRepPCurve {
            face_id: plan.keep,
            loop_id: ring,
            edge_index,
            edge_id: row.edge.edge_id,
            parameter_range: t.edges[row.edge.edge_id.0].parameter_range,
            curve,
        });
    }
    t.faces[plan.keep.0].outer_loop = ring;
    for shell in &mut t.shells {
        shell.faces.retain(|&id| id != plan.retire);
    }
    let sources = result.face_sources[plan.retire.0].clone();
    for source in sources {
        if !result.face_sources[plan.keep.0].contains(&source) {
            result.face_sources[plan.keep.0].push(source);
        }
    }
    // 只暴露原compact/face-lineage/audit同一本体；旧audit不能冒充变更后的候选证明。
    result = crate::exact_brep_boolean::finalize_boolean_result(result, request.source.tolerance)
        .map_err(|error| Error::Boolean(Box::new(error)))?;
    super::super::analytic::validate_geometry(&result.topology, request.source.tolerance)?;
    Ok((result, Some(plan.old_side)))
}

#[cfg(test)]
mod tests;
