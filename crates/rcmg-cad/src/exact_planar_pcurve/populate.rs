//! 原平面封盖pcurve生成，度量与已获证Line边界共用Frame/残差/锚定正文。
use super::*;
pub(crate) fn populate_planar_face_pcurves_with_boundary<P: rcmg_mesh::PolygonBoundaryPolicy>(
    topology: &mut BRepTopology,
    face_id: FaceId,
    origin: XYZ<f32>,
    plane_u: XYZ<f32>,
    plane_v: XYZ<f32>,
    tolerance: f32,
) -> Result<(), PlanarPCurveError> {
    let coordinates = PlanarCoordinates::try_from_axes(origin, plane_u, plane_v, tolerance)?;
    let frame = [origin, plane_u, plane_v];
    let relations = if P::CERTIFIED_F32 {
        Some(
            rcmg_geometry::projection::PreparedPlanarParameterRelationsF32::new(&frame, tolerance)
                .map_err(|_| PlanarPCurveError::InvalidFrame)?,
        )
    } else {
        None
    };
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(PlanarPCurveError::InvalidTopology)?;
    let mut loop_ids = Vec::with_capacity(face.inner_loops.len() + 1);
    loop_ids.push(face.outer_loop);
    loop_ids.extend(face.inner_loops.iter().copied());
    for loop_id in loop_ids {
        let oriented_edges = topology
            .loops
            .get(loop_id.0)
            .ok_or(PlanarPCurveError::InvalidTopology)?
            .edges
            .clone();
        for (edge_index, oriented) in oriented_edges.iter().enumerate() {
            if topology.pcurve(face_id, loop_id, edge_index).is_some() {
                continue;
            }
            let edge = topology
                .edges
                .get(oriented.edge_id.0)
                .ok_or(PlanarPCurveError::InvalidTopology)?;
            let range = edge.parameter_range;
            certify_parameter_range::<P>(&edge.curve, range, tolerance)?;
            let curve = coordinates.project_curve(&edge.curve, range)?;
            let start = topology
                .vertices
                .get(edge.start_vertex.0)
                .ok_or(PlanarPCurveError::InvalidTopology)?
                .point;
            let end = topology
                .vertices
                .get(edge.end_vertex.0)
                .ok_or(PlanarPCurveError::InvalidTopology)?
                .point;
            let first_uv = coordinates.project_point(start)?;
            let last_uv = coordinates.project_point(end)?;
            let curve = if let Some(relations) = &relations {
                use rcmg_geometry::point_distance::{
                    PointDistanceRelation, classify_interval_point_distance,
                    line_point_interval_f32,
                };
                // 原生Line投影仍是Line；stored端口的容差不是改写其参数几何的指令。
                // 用来源三维长度核native端点，不能直接把tol当非单位Frame的UV距离。
                let (
                    CurveGeometry::Line { start: a, end: b },
                    ParametricCurve2D::Line { origin, direction },
                ) = (&edge.curve, &curve)
                else {
                    return Err(PlanarPCurveError::InvalidTopology);
                };
                // Gram逆/UV系数均有f32舍入，须再由唯一关系核认证整段原trim，不只看有限值。
                if !relations
                    .certify_line([*origin, *direction], [*a, *b], [range.0, range.1])
                    .map_err(|_| PlanarPCurveError::EndpointMismatch)?
                {
                    return Err(PlanarPCurveError::EndpointMismatch);
                }
                for (parameter, stored) in [(range.0, start), (range.1, end)] {
                    let native = line_point_interval_f32(
                        *a,
                        *b,
                        rcmg_scalar::Interval64::point(f64::from(parameter))
                            .expect("原native参数已核有限"),
                    )
                    .map_err(|_| PlanarPCurveError::EndpointMismatch)?;
                    if !matches!(
                        classify_interval_point_distance(native, stored, tolerance),
                        Ok(PointDistanceRelation::Within)
                    ) {
                        return Err(PlanarPCurveError::EndpointMismatch);
                    }
                }
                curve
            } else {
                anchor_parameter_endpoints(curve, range, first_uv, last_uv, tolerance)?
            };
            topology.add_pcurve(BRepPCurve {
                face_id,
                loop_id,
                edge_index,
                edge_id: oriented.edge_id,
                curve,
                parameter_range: range,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod native_line_tests;

/// 只决定原生参数域准入；参数无长度量纲，严格Line不拿世界tol删正span。
/// 默认公共入口保旧Metric；所有原参数值、方向、曲线与端点残差仍由原Owner处理。
pub(crate) fn certify_parameter_range<P: rcmg_mesh::PolygonBoundaryPolicy>(
    curve: &CurveGeometry,
    range: (f32, f32),
    tolerance: f32,
) -> Result<(), PlanarPCurveError> {
    let span = range.1 - range.0;
    let invalid = if P::CERTIFIED_F32 {
        !matches!(curve, CurveGeometry::Line { .. }) || !span.is_finite() || span == 0.
    } else {
        span.abs() <= tolerance
    };
    if !range.0.is_finite() || !range.1.is_finite() || invalid {
        Err(PlanarPCurveError::InvalidParameterRange)
    } else {
        Ok(())
    }
}
