//! 沿线折弯带的解析圆柱 B-Rep 构造。

use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

use crate::sheet_metal::SheetMetalRule;
use crate::sheet_metal_bend::SketchedBendLayout;
use crate::{ExactExtrudeResult, ExactProfileEdge, ExactProfileLoop, ExactProfileRegion};

const TOLERANCE: f32 = 1.0e-6;

/// 折弯带精确构造失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SketchedBendBRepError {
    #[doc = "钣金规则未通过有效性校验。"] InvalidRule,
    #[doc = "折弯布局退化或与钣金规则不一致。"] InvalidLayout,
    #[doc = "精确 B-Rep 构造失败，并携带底层错误消息。"] Construction(&'static str),
}

impl fmt::Display for SketchedBendBRepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule => formatter.write_str("沿线折弯钣金规则无效"),
            Self::InvalidLayout => formatter.write_str("沿线折弯布局退化或与钣金规则不一致"),
            Self::Construction(message) => write!(formatter, "折弯带精确 B-Rep 构造失败: {message}"),
        }
    }
}

impl std::error::Error for SketchedBendBRepError {}

/// 构造由固定连接面、内外圆柱面和移动连接面围成的连续折弯带。
///
/// 两个连接面保持完整，调用方负责将固定面板及变换后的移动面板连接到折弯带。
pub fn build_sketched_bend_brep(
    source_prefix: &str,
    layout: &SketchedBendLayout,
    rule: SheetMetalRule,
) -> Result<ExactExtrudeResult, SketchedBendBRepError> {
    rule.validate().map_err(|_| SketchedBendBRepError::InvalidRule)?;
    let axis_vector = layout.fixed_tangent_end - layout.fixed_tangent_start;
    let width = axis_vector.length();
    let neutral_expected = rule.default_inside_radius + rule.k_factor * rule.thickness;
    if source_prefix.is_empty()
        || width <= TOLERANCE
        || layout.neutral_radius <= TOLERANCE
        || (layout.neutral_radius - neutral_expected).abs() > TOLERANCE.max(neutral_expected * 1.0e-5)
    {
        return Err(SketchedBendBRepError::InvalidLayout);
    }
    let axis = axis_vector / width;
    if axis.dot(layout.axis_direction).abs() < 1.0 - 1.0e-5 {
        return Err(SketchedBendBRepError::InvalidLayout);
    }
    let center = layout.bend_center_axis_start;
    let radial_start = unit(layout.fixed_tangent_start - center)
        .ok_or(SketchedBendBRepError::InvalidLayout)?;
    let radial_end = unit(layout.moving_formed_tangent_start - center)
        .ok_or(SketchedBendBRepError::InvalidLayout)?;
    let cosine = radial_start.dot(radial_end).clamp(-1.0, 1.0);
    let sweep = cosine.acos();
    if sweep <= TOLERANCE || sweep >= core::f32::consts::PI - TOLERANCE {
        return Err(SketchedBendBRepError::InvalidLayout);
    }
    let orientation = radial_start.cross(radial_end).dot(axis);
    if orientation.abs() <= TOLERANCE {
        return Err(SketchedBendBRepError::InvalidLayout);
    }
    let sweep_axis = axis * orientation.signum();
    let inside_radius = rule.default_inside_radius;
    let outside_radius = inside_radius + rule.thickness;
    if inside_radius <= TOLERANCE || outside_radius <= inside_radius {
        return Err(SketchedBendBRepError::InvalidLayout);
    }

    let inner_fixed = center + radial_start * inside_radius;
    let outer_fixed = center + radial_start * outside_radius;
    let inner_moving = center + radial_end * inside_radius;
    let outer_moving = center + radial_end * outside_radius;
    let name = |role: &str| format!("{source_prefix}/{role}");
    let region = ExactProfileRegion {
        source_name: name("region"),
        outer: ExactProfileLoop {
            source_name: name("outline"),
            edges: vec![
                line(name("fixed_connection"), inner_fixed, outer_fixed),
                arc(
                    name("outer_bend"), center, sweep_axis, radial_start,
                    outside_radius, 0.0, sweep, outer_fixed, outer_moving,
                ),
                line(name("moving_connection"), outer_moving, inner_moving),
                arc(
                    name("inner_bend"), center, sweep_axis, radial_start,
                    inside_radius, sweep, 0.0, inner_moving, inner_fixed,
                ),
            ],
        },
        holes: Vec::new(),
    };
    crate::extrude_exact_regions(
        &[region],
        center,
        radial_start,
        sweep_axis.cross(radial_start),
        axis_vector,
        TOLERANCE,
    )
    .map_err(SketchedBendBRepError::Construction)
}

fn line(source_name: String, start: XYZ<f32>, end: XYZ<f32>) -> ExactProfileEdge {
    ExactProfileEdge {
        source_name,
        start,
        end,
        curve: CurveGeometry::Line { start, end },
        parameter_range: (0.0, 1.0),
    }
}

#[allow(clippy::too_many_arguments)]
fn arc(
    source_name: String,
    center: XYZ<f32>,
    normal: XYZ<f32>,
    reference_direction: XYZ<f32>,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    start: XYZ<f32>,
    end: XYZ<f32>,
) -> ExactProfileEdge {
    ExactProfileEdge {
        source_name,
        start,
        end,
        curve: CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        },
        parameter_range: (start_angle, end_angle),
    }
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length.is_finite() && length > TOLERANCE).then(|| value / length)
}
