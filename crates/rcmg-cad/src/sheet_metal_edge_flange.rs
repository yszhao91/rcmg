//! 边线法兰的领域定义、折弯几何和展开计算。
//!
//! 本模块只负责确定性数学，不依赖文档、选择、渲染或命令系统。

use core::fmt;

use rcmg_core::XYZ;

use crate::sheet_metal::SheetMetalRule;

const DEFAULT_TOLERANCE: f32 = 1.0e-6;

/// 法兰长度的标注基准。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeFlangeLengthReference {
    /// 从折弯结束切线量到法兰自由端。
    Tangent,
    /// 从内侧虚拟尖角量到法兰自由端。
    InnerVirtualSharp,
    /// 从外侧虚拟尖角量到法兰自由端。
    OuterVirtualSharp,
}

/// 法兰材料相对所选边的布置侧。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeFlangeMaterialSide {
    /// 材料位于所选边指向的正向一侧。
    Forward,
    /// 材料位于所选边指向的反向一侧。
    Reverse,
}

/// 边线法兰的几何输入。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeFlangeInput {
    /// 所选直边起点。
    pub edge_start: XYZ<f32>,
    /// 所选直边终点。
    pub edge_end: XYZ<f32>,
    /// 基板外法向。
    pub base_normal: XYZ<f32>,
    /// 基板上从实体指向法兰的方向。
    pub outward_direction: XYZ<f32>,
}

/// 边线法兰的参数定义。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeFlangeDefinition {
    /// 从展开共面状态转向成形状态的有符号角，范围 `(-PI, PI)`。
    pub bend_angle_radians: f32,
    /// 按 `length_reference` 解释的法兰长度。
    pub flange_length: f32,
    /// 法兰长度标注基准。
    pub length_reference: EdgeFlangeLengthReference,
    /// 材料侧。
    pub material_side: EdgeFlangeMaterialSide,
    /// 起点侧间隙。
    pub start_gap: f32,
    /// 终点侧间隙。
    pub end_gap: f32,
}

/// 一条折弯在展开图中的权威记录。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatPatternBend {
    /// 折弯线起点，以所选边起点为二维原点，X 沿边，Y 指向法兰。
    pub line_start: [f32; 2],
    /// 折弯线终点。
    pub line_end: [f32; 2],
    /// 折弯带在法兰方向上的起始坐标。
    pub zone_start: f32,
    /// 折弯带在法兰方向上的结束坐标。
    pub zone_end: f32,
    /// 有符号折弯角。
    pub angle_radians: f32,
    /// 内侧半径。
    pub inside_radius: f32,
    /// 中性层折弯半径。
    pub neutral_radius: f32,
    /// 折弯余量。
    pub bend_allowance: f32,
}

/// 边线法兰的完整求值结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeFlangeLayout {
    /// 消除端部间隙后的折弯轴起点。
    pub axis_start: XYZ<f32>,
    /// 消除端部间隙后的折弯轴终点。
    pub axis_end: XYZ<f32>,
    /// 单位折弯轴方向。
    pub axis_direction: XYZ<f32>,
    /// 单位基板外法向。
    pub base_normal: XYZ<f32>,
    /// 单位法兰延伸方向。
    pub flange_direction: XYZ<f32>,
    /// 单位法兰外法向。
    pub flange_normal: XYZ<f32>,
    /// 中性层圆弧轴线上的圆心起点。
    pub neutral_center_start: XYZ<f32>,
    /// 中性层圆弧轴线上的圆心终点。
    pub neutral_center_end: XYZ<f32>,
    /// 中性层折弯起始切线点。
    pub neutral_tangent_start: XYZ<f32>,
    /// 中性层折弯结束切线点。
    pub neutral_tangent_end: XYZ<f32>,
    /// 法兰自由端中性层起点。
    pub free_edge_start: XYZ<f32>,
    /// 法兰自由端中性层终点。
    pub free_edge_end: XYZ<f32>,
    /// 法兰切线段的真实长度。
    pub tangent_length: f32,
    /// 中性层半径。
    pub neutral_radius: f32,
    /// 折弯余量。
    pub bend_allowance: f32,
    /// 外侧退让量。
    pub outside_setback: f32,
    /// 折弯扣除量。
    pub bend_deduction: f32,
    /// 展开折弯记录。
    pub flat_pattern: FlatPatternBend,
}

/// 边线法兰计算错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeFlangeError {
    #[doc = "钣金规则未通过有效性校验。"] InvalidRule,
    #[doc = "选定边长度不足以确定法兰轴向。"] DegenerateEdge,
    #[doc = "基板法向或外侧方向无法形成有效局部坐标系。"] InvalidFrame,
    #[doc = "法兰折弯角超出有效范围。"] InvalidAngle,
    #[doc = "法兰长度不是有限正数。"] InvalidLength,
    #[doc = "端部间隙不是有限非负数或耗尽可用边长。"] InvalidGap,
}

impl fmt::Display for EdgeFlangeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidRule => "钣金规则无效",
            Self::DegenerateEdge => "所选边长度不足",
            Self::InvalidFrame => "边方向、板法向与外伸方向不能构成正交标架",
            Self::InvalidAngle => "折弯角必须远离 0 和 PI",
            Self::InvalidLength => "法兰长度不足以满足所选标注基准",
            Self::InvalidGap => "端部间隙无效或完全吃掉所选边",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for EdgeFlangeError {}

/// 计算边线法兰的成形姿态和展开数据。
pub fn calculate_edge_flange(
    input: EdgeFlangeInput,
    definition: EdgeFlangeDefinition,
    rule: SheetMetalRule,
) -> Result<EdgeFlangeLayout, EdgeFlangeError> {
    rule.validate().map_err(|_| EdgeFlangeError::InvalidRule)?;
    let edge_vector = input.edge_end - input.edge_start;
    let edge_length = norm(edge_vector);
    if edge_length <= DEFAULT_TOLERANCE {
        return Err(EdgeFlangeError::DegenerateEdge);
    }
    let axis = edge_vector * (1.0 / edge_length);
    let normal = normalize(input.base_normal).ok_or(EdgeFlangeError::InvalidFrame)?;
    let outward = reject(input.outward_direction, axis);
    let outward = normalize(reject(outward, normal)).ok_or(EdgeFlangeError::InvalidFrame)?;
    if dot(axis, normal).abs() > 1.0e-4 || dot(axis, outward).abs() > 1.0e-4 {
        return Err(EdgeFlangeError::InvalidFrame);
    }
    let angle = definition.bend_angle_radians;
    if !angle.is_finite()
        || angle.abs() <= DEFAULT_TOLERANCE
        || angle.abs() >= core::f32::consts::PI - DEFAULT_TOLERANCE
    {
        return Err(EdgeFlangeError::InvalidAngle);
    }
    if !definition.start_gap.is_finite()
        || !definition.end_gap.is_finite()
        || definition.start_gap < 0.0
        || definition.end_gap < 0.0
        || definition.start_gap + definition.end_gap >= edge_length - DEFAULT_TOLERANCE
    {
        return Err(EdgeFlangeError::InvalidGap);
    }

    let sign = if angle.is_sign_positive() { 1.0 } else { -1.0 };
    let material_sign = match definition.material_side {
        EdgeFlangeMaterialSide::Forward => 1.0,
        EdgeFlangeMaterialSide::Reverse => -1.0,
    };
    let neutral_radius = rule.default_inside_radius + rule.k_factor * rule.thickness;
    let bend_allowance = neutral_radius * angle.abs();
    let outside_setback = (rule.default_inside_radius + rule.thickness)
        * (angle.abs() * 0.5).tan();
    let inside_setback = rule.default_inside_radius * (angle.abs() * 0.5).tan();
    let bend_deduction = 2.0 * outside_setback - bend_allowance;
    let tangent_length = match definition.length_reference {
        EdgeFlangeLengthReference::Tangent => definition.flange_length,
        EdgeFlangeLengthReference::InnerVirtualSharp => {
            definition.flange_length - inside_setback
        }
        EdgeFlangeLengthReference::OuterVirtualSharp => {
            definition.flange_length - outside_setback
        }
    };
    if !tangent_length.is_finite() || tangent_length <= DEFAULT_TOLERANCE {
        return Err(EdgeFlangeError::InvalidLength);
    }

    let axis_start = input.edge_start + axis * definition.start_gap;
    let axis_end = input.edge_end - axis * definition.end_gap;
    let base_direction = outward * material_sign;
    // 由实际外伸切向反求起始半径，保证任意边方向和标架手性下圆弧均与基板相切。
    let start_radius = cross(base_direction, axis) * (sign * neutral_radius);
    let center_start = axis_start - start_radius;
    let center_end = axis_end - start_radius;
    let flange_direction = rotate_about_axis(base_direction, axis, angle);
    let flange_normal = rotate_about_axis(normal, axis, angle);
    let tangent_end_start = center_start + rotate_about_axis(start_radius, axis, angle);
    let tangent_end_end = center_end + rotate_about_axis(start_radius, axis, angle);
    let free_edge_start = tangent_end_start + flange_direction * tangent_length;
    let free_edge_end = tangent_end_end + flange_direction * tangent_length;
    let effective_width = edge_length - definition.start_gap - definition.end_gap;
    Ok(EdgeFlangeLayout {
        axis_start,
        axis_end,
        axis_direction: axis,
        base_normal: normal,
        flange_direction,
        flange_normal,
        neutral_center_start: center_start,
        neutral_center_end: center_end,
        neutral_tangent_start: axis_start,
        neutral_tangent_end: tangent_end_start,
        free_edge_start,
        free_edge_end,
        tangent_length,
        neutral_radius,
        bend_allowance,
        outside_setback,
        bend_deduction,
        flat_pattern: FlatPatternBend {
            line_start: [definition.start_gap, 0.0],
            line_end: [definition.start_gap + effective_width, 0.0],
            zone_start: 0.0,
            zone_end: bend_allowance,
            angle_radians: angle,
            inside_radius: rule.default_inside_radius,
            neutral_radius,
            bend_allowance,
        },
    })
}

fn dot(left: XYZ<f32>, right: XYZ<f32>) -> f32 {
    left.x * right.x + left.y * right.y + left.z * right.z
}

fn norm(value: XYZ<f32>) -> f32 {
    dot(value, value).sqrt()
}

fn normalize(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = norm(value);
    (length > DEFAULT_TOLERANCE && length.is_finite()).then(|| value * (1.0 / length))
}

fn reject(value: XYZ<f32>, axis: XYZ<f32>) -> XYZ<f32> {
    value - axis * dot(value, axis)
}

fn cross(left: XYZ<f32>, right: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        left.y * right.z - left.z * right.y,
        left.z * right.x - left.x * right.z,
        left.x * right.y - left.y * right.x,
    )
}

fn rotate_about_axis(value: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let cosine = angle.cos();
    let sine = angle.sin();
    value * cosine + cross(axis, value) * sine + axis * (dot(axis, value) * (1.0 - cosine))
}
