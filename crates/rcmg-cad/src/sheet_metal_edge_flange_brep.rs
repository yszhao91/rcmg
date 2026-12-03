//! 边线法兰连续折弯体的精确 B-Rep 构造。

use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

use crate::sheet_metal::SheetMetalRule;
use crate::sheet_metal_edge_flange::EdgeFlangeLayout;
use crate::{ExactExtrudeResult, ExactProfileEdge, ExactProfileLoop, ExactProfileRegion};

const TOLERANCE: f32 = 1.0e-6;

/// 边线法兰精确构造错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdgeFlangeBRepError {
    #[doc = "钣金规则未通过有效性校验。"] InvalidRule,
    #[doc = "边法兰布局退化或与钣金规则不一致。"] InvalidLayout,
    #[doc = "精确 B-Rep 构造失败，并携带底层错误消息。"] Construction(&'static str),
}

impl fmt::Display for EdgeFlangeBRepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule => formatter.write_str("边线法兰钣金规则无效"),
            Self::InvalidLayout => formatter.write_str("边线法兰布局退化或与规则不一致"),
            Self::Construction(message) => write!(formatter, "边线法兰精确 B-Rep 构造失败: {message}"),
        }
    }
}

impl std::error::Error for EdgeFlangeBRepError {}

/// 构造包含圆柱折弯区和直法兰区的单一连续精确实体。
///
/// 返回体在基板切线处保留完整连接面，调用方负责使用钣金连接器把它并入基体。
pub fn build_edge_flange_brep(
    source_prefix: &str,
    layout: &EdgeFlangeLayout,
    rule: SheetMetalRule,
) -> Result<ExactExtrudeResult, EdgeFlangeBRepError> {
    rule.validate().map_err(|_| EdgeFlangeBRepError::InvalidRule)?;
    let axis_vector = layout.axis_end - layout.axis_start;
    let width = axis_vector.length();
    if source_prefix.is_empty()
        || width <= TOLERANCE
        || layout.neutral_radius <= TOLERANCE
        || layout.tangent_length <= TOLERANCE
    {
        return Err(EdgeFlangeBRepError::InvalidLayout);
    }
    let axis = axis_vector / width;
    let angle = layout.flat_pattern.angle_radians;
    let sweep = angle.abs();
    let sweep_axis = axis * angle.signum();
    let center = layout.neutral_center_start;
    let radial_start = unit(layout.neutral_tangent_start - center)
        .ok_or(EdgeFlangeBRepError::InvalidLayout)?;
    let radial_end = unit(layout.neutral_tangent_end - center)
        .ok_or(EdgeFlangeBRepError::InvalidLayout)?;
    let inside_radius = rule.default_inside_radius;
    let outside_radius = inside_radius + rule.thickness;
    if inside_radius <= TOLERANCE || outside_radius <= inside_radius {
        return Err(EdgeFlangeBRepError::InvalidLayout);
    }

    let inner_start = center + radial_start * inside_radius;
    let outer_start = center + radial_start * outside_radius;
    let inner_end = center + radial_end * inside_radius;
    let outer_end = center + radial_end * outside_radius;
    let inner_free = inner_end + layout.flange_direction * layout.tangent_length;
    let outer_free = outer_end + layout.flange_direction * layout.tangent_length;
    let name = |role: &str| format!("{source_prefix}/{role}");
    let edges = vec![
        line(name("base_connection"), inner_start, outer_start),
        arc(
            name("outer_bend"), center, sweep_axis, radial_start,
            outside_radius, 0.0, sweep, outer_start, outer_end,
        ),
        line(name("outer_flange"), outer_end, outer_free),
        line(name("free_edge"), outer_free, inner_free),
        line(name("inner_flange"), inner_free, inner_end),
        arc(
            name("inner_bend"), center, sweep_axis, radial_start,
            inside_radius, sweep, 0.0, inner_end, inner_start,
        ),
    ];
    let region = ExactProfileRegion {
        source_name: name("region"),
        outer: ExactProfileLoop { source_name: name("outline"), edges },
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
    .map_err(EdgeFlangeBRepError::Construction)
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
