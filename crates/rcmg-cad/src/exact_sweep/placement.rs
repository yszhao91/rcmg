//! 截面本地坐标与扫掠标架之间的曲线变换。
use super::*;
use crate::ExactProfileEdge;
pub(super) fn local_edge(
    edge: &ExactProfileEdge,
    center: XYZ<f32>,
    u: XYZ<f32>,
    v: XYZ<f32>,
) -> Result<ExactProfileEdge, &'static str> {
    Ok(ExactProfileEdge {
        source_name: edge.source_name.clone(),
        start: local_point(edge.start, center, u, v),
        end: local_point(edge.end, center, u, v),
        curve: local_curve(&edge.curve, center, u, v)?,
        parameter_range: edge.parameter_range,
    })
}
fn local_curve(
    curve: &CurveGeometry,
    center: XYZ<f32>,
    u: XYZ<f32>,
    v: XYZ<f32>,
) -> Result<CurveGeometry, &'static str> {
    Ok(match curve {
        CurveGeometry::Nurbs(value) => {
            CurveGeometry::Nurbs(value.transformed(|point| local_point(point, center, u, v)))
        }
        CurveGeometry::Line { start, end } => CurveGeometry::Line {
            start: local_point(*start, center, u, v),
            end: local_point(*end, center, u, v),
        },
        CurveGeometry::Arc {
            center: origin,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::Arc {
            center: local_point(*origin, center, u, v),
            radius: *radius,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::CircularArc {
            center: origin,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: local_point(*origin, center, u, v),
            normal: local_vector(*normal, u, v),
            reference_direction: local_vector(*reference_direction, u, v),
            radius: *radius,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::SweepRail { .. } | CurveGeometry::LoftRail { .. } => {
            return Err("扫掠截面不能引用程序化轨迹边");
        }
    })
}
pub(super) fn place_curve(curve: &CurveGeometry, frame: SweepFrame) -> CurveGeometry {
    match curve {
        CurveGeometry::Nurbs(value) => {
            CurveGeometry::Nurbs(value.transformed(|point| place(frame, point)))
        }
        CurveGeometry::Line { start, end } => CurveGeometry::Line {
            start: place(frame, *start),
            end: place(frame, *end),
        },
        CurveGeometry::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: place(frame, *center),
            normal: frame.tangent,
            reference_direction: frame.x_axis,
            radius: *radius * frame.scale,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: place(frame, *center),
            normal: place_vector(frame, *normal),
            reference_direction: place_vector(frame, *reference_direction),
            radius: *radius * frame.scale,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::SweepRail {
            law,
            profile_offset,
        } => CurveGeometry::SweepRail {
            law: law.clone(),
            profile_offset: *profile_offset,
        },
        CurveGeometry::LoftRail {
            section_points,
            closed,
            smooth,
        } => CurveGeometry::LoftRail {
            section_points: section_points
                .iter()
                .map(|point| place(frame, *point))
                .collect(),
            closed: *closed,
            smooth: *smooth,
        },
    }
}
fn local_point(point: XYZ<f32>, center: XYZ<f32>, u: XYZ<f32>, v: XYZ<f32>) -> XYZ<f32> {
    let value = point - center;
    XYZ::new(value.dot(u), value.dot(v), value.dot(u.cross(v)))
}
fn local_vector(value: XYZ<f32>, u: XYZ<f32>, v: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(value.dot(u), value.dot(v), value.dot(u.cross(v)))
}
pub(super) fn place(frame: SweepFrame, point: XYZ<f32>) -> XYZ<f32> {
    frame.origin
        + frame.x_axis * (point.x * frame.scale)
        + frame.y_axis * (point.y * frame.scale)
        + frame.tangent * point.z
}
fn place_vector(frame: SweepFrame, value: XYZ<f32>) -> XYZ<f32> {
    frame.x_axis * value.x + frame.y_axis * value.y + frame.tangent * value.z
}

pub(super) fn region_center(region: &ExactProfileRegion, fallback: XYZ<f32>) -> XYZ<f32> {
    if region.outer.edges.is_empty() {
        fallback
    } else {
        region
            .outer
            .edges
            .iter()
            .fold(XYZ::new(0.0, 0.0, 0.0), |sum, edge| sum + edge.start)
            / region.outer.edges.len() as f32
    }
}
