//! 开放交线端点到权威面边界的有界恢复容差。

use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, EdgeId, EdgeProjectionOptions, FaceBoundaryAnchorError, FaceId,
    PCurveDomainOptions, locate_face_boundary_point, project_point_to_brep_edge,
};

use crate::exact_intersection_trim::FaceParameterization;
use crate::{
    BoundaryResidualDiagnostic, IntersectionFaceRef, IntersectionMaterializeError,
    IntersectionMaterializeOptions, IntersectionNodeId, OpenChainEndpoint,
};

#[derive(Debug, Clone, Copy)]
pub(super) struct BoundaryRecoveryContext<'a> {
    pub source_face: IntersectionFaceRef,
    pub target_face: FaceId,
    pub node: IntersectionNodeId,
    pub endpoint: OpenChainEndpoint,
    pub surface: FaceParameterization<'a>,
    pub inward_points: [XYZ<f32>; 3],
}

#[derive(Debug, Clone, Copy)]
struct BoundaryProjectionWitness {
    edge: EdgeId,
    parameter: f32,
    point: XYZ<f32>,
    distance: f32,
}

#[derive(Debug, Clone, Copy)]
struct ParameterBoundaryWitness {
    edge: EdgeId,
    parameter: f32,
    sample_index: usize,
    uv_distance: f32,
    curve_point: XYZ<f32>,
    curve_residual: f32,
}

pub(super) fn boundary_projection_options(
    topology: &BRepTopology,
    context: BoundaryRecoveryContext<'_>,
    point: XYZ<f32>,
    graph_tolerance: f32,
    materialize: IntersectionMaterializeOptions,
    base: EdgeProjectionOptions,
) -> Result<EdgeProjectionOptions, IntersectionMaterializeError> {
    match locate_face_boundary_point(topology, context.target_face, point, base) {
        Ok(_) => return Ok(base),
        Err(FaceBoundaryAnchorError::NotOnBoundary) => {}
        Err(error) => return Err(IntersectionMaterializeError::BoundaryAnchor(error)),
    }
    let numerical_floor = f32::EPSILON * coordinate_scale(topology, point) * 32.0;
    let requested = (materialize.geometric_tolerance * 64.0)
        .max(graph_tolerance * 4.0)
        .max(materialize.surface_tolerance * 16.0)
        .max(numerical_floor);
    // 上限同时受输入绝对公差、交线图焊接公差和 f32 尺度下限约束，不能随
    // 搜索失败次数增长。16 个 ULP 预算用于吸收裁剪与反投影的串联误差。
    let limit = (materialize.geometric_tolerance * 1_024.0)
        .max(graph_tolerance * 64.0)
        .max(numerical_floor * 16.0);
    let nearest = nearest_boundary_projection(topology, context.target_face, point, base)?;
    if nearest.distance > limit {
        let surface_uv = context
            .surface
            .project(point, materialize.surface_tolerance)
            .ok();
        let surface_point = surface_uv.map(|uv| context.surface.evaluate(uv));
        let surface_residual = surface_point.map(|projected| (projected - point).length());
        let domain_locations = endpoint_domain_locations(topology, context, materialize);
        let parameter_boundary = nearest_parameter_boundary(topology, context, point, surface_uv);
        return Err(IntersectionMaterializeError::BoundaryResidualExceeded(
            alloc::boxed::Box::new(BoundaryResidualDiagnostic {
                source_face: context.source_face,
                target_face: context.target_face,
                node: context.node,
                endpoint: context.endpoint,
                point_bits: [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()],
                boundary_edge: nearest.edge,
                boundary_parameter_bits: nearest.parameter.to_bits(),
                boundary_point_bits: [
                    nearest.point.x.to_bits(),
                    nearest.point.y.to_bits(),
                    nearest.point.z.to_bits(),
                ],
                surface_uv_bits: surface_uv.map(|uv| [uv[0].to_bits(), uv[1].to_bits()]),
                surface_point_bits: surface_point.map(|projected| {
                    [
                        projected.x.to_bits(),
                        projected.y.to_bits(),
                        projected.z.to_bits(),
                    ]
                }),
                surface_residual_bits: surface_residual.map(f32::to_bits),
                domain_locations,
                parameter_boundary_edge: parameter_boundary.map(|witness| witness.edge),
                parameter_boundary_parameter_bits: parameter_boundary
                    .map(|witness| witness.parameter.to_bits()),
                parameter_boundary_uv_distance_bits: parameter_boundary
                    .map(|witness| witness.uv_distance.to_bits()),
                parameter_boundary_curve_point_bits: parameter_boundary.map(|witness| {
                    [
                        witness.curve_point.x.to_bits(),
                        witness.curve_point.y.to_bits(),
                        witness.curve_point.z.to_bits(),
                    ]
                }),
                parameter_boundary_curve_residual_bits: parameter_boundary
                    .map(|witness| witness.curve_residual.to_bits()),
                distance_bits: nearest.distance.to_bits(),
                limit_bits: limit.to_bits(),
            }),
        ));
    }
    let recovery = EdgeProjectionOptions {
        geometric_tolerance: requested.max(nearest.distance * (1.0 + f32::EPSILON * 8.0)),
        ..base
    };
    locate_face_boundary_point(topology, context.target_face, point, recovery)
        .map(|_| recovery)
        .map_err(IntersectionMaterializeError::BoundaryAnchor)
}

fn nearest_parameter_boundary(
    topology: &BRepTopology,
    context: BoundaryRecoveryContext<'_>,
    point: XYZ<f32>,
    surface_uv: Option<[f32; 2]>,
) -> Option<ParameterBoundaryWitness> {
    let target = surface_uv?;
    let face = topology.faces.get(context.target_face.0)?;
    let period = context.surface.u_period();
    let mut nearest = None::<ParameterBoundaryWitness>;
    for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
        let boundary = topology.loops.get(loop_id.0)?;
        for (index, occurrence) in boundary.edges.iter().enumerate() {
            let pcurve = topology.pcurve(context.target_face, loop_id, index)?;
            for sample_index in 0..=64 {
                let fraction = sample_index as f32 / 64.0;
                let parameter = pcurve.parameter_range.0
                    + (pcurve.parameter_range.1 - pcurve.parameter_range.0) * fraction;
                let mut uv = pcurve.curve.evaluate(parameter).ok()?;
                if period.is_finite() && period > 0.0 {
                    uv[0] += ((target[0] - uv[0]) / period).round() * period;
                }
                let uv_distance = (target[0] - uv[0]).hypot(target[1] - uv[1]);
                let edge = topology.edges.get(occurrence.edge_id.0)?;
                let curve_point = rcmg_topo::evaluate_curve(&edge.curve, parameter);
                let witness = ParameterBoundaryWitness {
                    edge: occurrence.edge_id,
                    parameter,
                    sample_index,
                    uv_distance,
                    curve_point,
                    curve_residual: (curve_point - point).length(),
                };
                if nearest.is_none_or(|current| {
                    (witness.uv_distance, witness.edge.0, sample_index)
                        < (current.uv_distance, current.edge.0, current.sample_index)
                }) {
                    nearest = Some(witness);
                }
            }
        }
    }
    nearest
}

fn endpoint_domain_locations(
    topology: &BRepTopology,
    context: BoundaryRecoveryContext<'_>,
    materialize: IntersectionMaterializeOptions,
) -> Option<[rcmg_topo::ParameterFaceLocation; 3]> {
    let domain = crate::exact_face_preparation::prepare_tessellated_face_domain(
        topology,
        context.target_face,
        PCurveDomainOptions {
            tolerance: materialize.parameter_tolerance,
            max_depth: materialize.max_depth,
        },
    )
    .ok()?;
    let mut locations = [rcmg_topo::ParameterFaceLocation::Outside; 3];
    for (index, point) in context.inward_points.into_iter().enumerate() {
        let uv = context
            .surface
            .project(point, materialize.surface_tolerance)
            .ok()?;
        locations[index] = domain.classify_periodic(uv, context.surface.u_period());
    }
    Some(locations)
}

fn nearest_boundary_projection(
    topology: &BRepTopology,
    face_id: FaceId,
    point: XYZ<f32>,
    base: EdgeProjectionOptions,
) -> Result<BoundaryProjectionWitness, IntersectionMaterializeError> {
    let face = topology.faces.get(face_id.0).ok_or_else(invalid_topology)?;
    let mut nearest = None::<BoundaryProjectionWitness>;
    let mut skipped_invalid_edge = false;
    for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
        let boundary = topology.loops.get(loop_id.0).ok_or_else(invalid_topology)?;
        for occurrence in &boundary.edges {
            let projection = match project_point_to_brep_edge(
                topology,
                occurrence.edge_id,
                point,
                base,
            ) {
                Ok(projection) => projection,
                Err(rcmg_topo::EdgeProjectionError::InvalidEdge) => {
                    skipped_invalid_edge = true;
                    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
                        let edge = &topology.edges[occurrence.edge_id.0];
                        let native_range = match &edge.curve {
                            rcmg_topo::CurveGeometry::Nurbs(curve) => {
                                let knots = curve.knots();
                                Some((
                                    knots[curve.degree()],
                                    knots[knots.len() - curve.degree() - 1],
                                ))
                            }
                            _ => None,
                        };
                        std::eprintln!(
                            "RCMG boundary projection failure: face={:?}, point={:?}, edge={:?}, curve={:?}, edge_range={:?}, native_range={:?}, error={:?}",
                            face_id,
                            point,
                            occurrence.edge_id,
                            rcmg_topo::diagnostics::curve_kind(&edge.curve),
                            edge.parameter_range,
                            native_range,
                            rcmg_topo::EdgeProjectionError::InvalidEdge,
                        );
                    }
                    continue;
                }
                Err(error) => {
                    return Err(IntersectionMaterializeError::BoundaryAnchor(
                        FaceBoundaryAnchorError::EdgeProjection(error),
                    ));
                }
            };
            let witness = BoundaryProjectionWitness {
                edge: occurrence.edge_id,
                parameter: projection.parameter,
                point: projection.point,
                distance: projection.distance,
            };
            if nearest.is_none_or(|current| {
                (witness.distance, witness.edge.0) < (current.distance, current.edge.0)
            }) {
                nearest = Some(witness);
            }
        }
    }
    nearest.ok_or_else(|| {
        if skipped_invalid_edge {
            IntersectionMaterializeError::BoundaryAnchor(FaceBoundaryAnchorError::EdgeProjection(
                rcmg_topo::EdgeProjectionError::InvalidEdge,
            ))
        } else {
            invalid_topology()
        }
    })
}

#[cfg(test)]
mod tests;

fn coordinate_scale(topology: &BRepTopology, point: XYZ<f32>) -> f32 {
    topology
        .vertices
        .iter()
        .flat_map(|vertex| {
            [
                vertex.point.x.abs(),
                vertex.point.y.abs(),
                vertex.point.z.abs(),
            ]
        })
        .fold(
            point.x.abs().max(point.y.abs()).max(point.z.abs()).max(1.0),
            f32::max,
        )
}

fn invalid_topology() -> IntersectionMaterializeError {
    IntersectionMaterializeError::BoundaryAnchor(FaceBoundaryAnchorError::InvalidTopology)
}
