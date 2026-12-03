//! 原参数Line和曲线平移；不改变支撑/natural参数含义。
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, ParametricCurve2D};
pub(super) fn parameter_line(
    start: [f32; 2],
    end: [f32; 2],
    parameter_range: (f32, f32),
) -> ParametricCurve2D {
    let scale = 1.0 / (parameter_range.1 - parameter_range.0);
    let direction = [(end[0] - start[0]) * scale, (end[1] - start[1]) * scale];
    ParametricCurve2D::Line {
        origin: [
            start[0] - direction[0] * parameter_range.0,
            start[1] - direction[1] * parameter_range.0,
        ],
        direction,
    }
}

pub(super) fn translate_curve(curve: &CurveGeometry, offset: XYZ<f32>) -> CurveGeometry {
    match curve {
        CurveGeometry::Nurbs(value) => CurveGeometry::Nurbs(value.translated(offset)),
        CurveGeometry::Line { start, end } => CurveGeometry::Line {
            start: *start + offset,
            end: *end + offset,
        },
        CurveGeometry::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::Arc {
            center: *center + offset,
            radius: *radius,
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
            center: *center + offset,
            normal: *normal,
            reference_direction: *reference_direction,
            radius: *radius,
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
            section_points: section_points.iter().map(|point| *point + offset).collect(),
            closed: *closed,
            smooth: *smooth,
        },
    }
}
