//! 真实Line支撑/稳定端点/Plane投影的唯一薄适配，Face与Root共用。
use super::super::DirectBodyLineError as Error;
use super::LineLengthPolicy;
use crate::constraints::ParametricCurve;
use crate::direct_body_source::{DecodedDirectBody, DirectBodySourceError as SourceError};
use crate::exact_planar_pcurve::PlanarCoordinates;
use rcmg_core::XYZ;
use rcmg_topo::{EdgeId, planar_arrangement::PlanarCurveInput};

pub(in crate::direct_body_source::line) fn project(
    decoded: &DecodedDirectBody,
    coordinates: &PlanarCoordinates,
    id: EdgeId,
    tolerance: f32,
    check_junction: impl FnMut([XYZ<f32>; 2]) -> Result<(), Error>,
) -> Result<PlanarCurveInput<usize, ParametricCurve>, Error> {
    with_parameters(
        decoded,
        coordinates,
        id,
        tolerance,
        None,
        LineLengthPolicy::SourceResolution,
        check_junction,
    )
}

pub(in crate::direct_body_source::line) fn with_parameters(
    decoded: &DecodedDirectBody,
    coordinates: &PlanarCoordinates,
    id: EdgeId,
    tolerance: f32,
    uv: Option<[[f32; 2]; 2]>,
    length_policy: LineLengthPolicy,
    mut check_junction: impl FnMut([XYZ<f32>; 2]) -> Result<(), Error>,
) -> Result<PlanarCurveInput<usize, ParametricCurve>, Error> {
    let project = |point| {
        coordinates
            .project_point(point)
            .map_err(|e| Error::from(SourceError::PlanarCoordinates(e)))
    };
    let edge = decoded
        .topology
        .edges
        .get(id.0)
        .ok_or(Error::UnsupportedSource)?;
    let rcmg_topo::CurveGeometry::Line { start, end } = edge.curve else {
        return Err(Error::UnsupportedSource);
    };
    let first = &decoded.topology.vertices[edge.start_vertex.0];
    let second = &decoded.topology.vertices[edge.end_vertex.0];
    for (parameter, vertex) in [
        (edge.parameter_range.0, first),
        (edge.parameter_range.1, second),
    ] {
        let interval = rcmg_geometry::point_distance::line_point_interval_f32(
            start,
            end,
            rcmg_scalar::Interval64::point(f64::from(parameter)).expect("原source已核有限参数"),
        )
        .map_err(|_| Error::UncertifiedJunction)?;
        let limit = tolerance.min(vertex.tolerance);
        let exact = limit == 0.
            && [
                (start.x, end.x, vertex.point.x),
                (start.y, end.y, vertex.point.y),
                (start.z, end.z, vertex.point.z),
            ]
            .into_iter()
            .all(|(a, b, p)| super::super::junctions::affine(a, b, parameter, p));
        if !exact {
            super::super::junctions::points::within(interval, vertex.point, limit)?;
        }
    }
    // 参数曲线已按同一预算认证；继续画沿原稳定Vertex，而非重算另一份舍入端点。
    let [a, b] = [first.point, second.point];
    length_policy.certify([a, b], tolerance)?;
    check_junction([a, b])?;
    let uv = match uv {
        Some(uv) => uv,
        None => [project(a)?, project(b)?],
    };
    Ok(super::line(id.0, uv))
}
