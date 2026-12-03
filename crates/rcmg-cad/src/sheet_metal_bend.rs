//! 沿线钣金折弯的中性层几何与制造尺寸定义。

use core::fmt;

use rcmg_core::XYZ;

const TOLERANCE: f32 = 1.0e-6;

/// 输入折弯线在平整状态中的尺寸基准。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendLineReference {
    /// 折弯线位于中性层折弯带中心。
    Center,
    /// 折弯线是固定面板的切线边界。
    FixedTangent,
    /// 折弯线是移动面板的切线边界。
    MovingTangent,
}

/// 沿线折弯的输入几何。移动侧方向必须位于板平面内并垂直于折弯线。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SketchedBendInput {
    #[doc = "平整状态下折弯线的起点。"] pub bend_line_start: XYZ<f32>,
    #[doc = "平整状态下折弯线的终点。"] pub bend_line_end: XYZ<f32>,
    #[doc = "平整板材的单位法向基准。"] pub sheet_normal: XYZ<f32>,
    #[doc = "板平面内由折弯线指向移动侧的方向。"] pub moving_side_direction: XYZ<f32>,
}

/// 沿线折弯的制造定义。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SketchedBendDefinition {
    /// 从平整状态到成形状态、绕折弯线方向右手旋转的有符号角。
    pub bend_angle_radians: f32,
    #[doc = "成形后的内侧折弯半径。"] pub inside_radius: f32,
    #[doc = "板材厚度。"] pub thickness: f32,
    #[doc = "中性层位置系数，取值范围为 `[0, 1]`。"] pub k_factor: f32,
    #[doc = "输入折弯线采用的尺寸基准。"] pub line_reference: BendLineReference,
}

/// 下游精确建模和展开共同消费的权威折弯布局。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SketchedBendLayout {
    #[doc = "由折弯线起点指向终点的单位轴向。"] pub axis_direction: XYZ<f32>,
    #[doc = "固定侧切线边界的起点。"] pub fixed_tangent_start: XYZ<f32>,
    #[doc = "固定侧切线边界的终点。"] pub fixed_tangent_end: XYZ<f32>,
    #[doc = "平整状态下移动侧切线边界的起点。"] pub moving_flat_tangent_start: XYZ<f32>,
    #[doc = "平整状态下移动侧切线边界的终点。"] pub moving_flat_tangent_end: XYZ<f32>,
    #[doc = "折弯圆心轴的起点。"] pub bend_center_axis_start: XYZ<f32>,
    #[doc = "折弯圆心轴的终点。"] pub bend_center_axis_end: XYZ<f32>,
    #[doc = "成形状态下移动侧切线边界的起点。"] pub moving_formed_tangent_start: XYZ<f32>,
    #[doc = "成形状态下移动侧切线边界的终点。"] pub moving_formed_tangent_end: XYZ<f32>,
    #[doc = "成形状态下移动面板的面内方向。"] pub formed_moving_direction: XYZ<f32>,
    #[doc = "成形状态下移动面板的法向。"] pub formed_moving_normal: XYZ<f32>,
    #[doc = "中性层折弯半径。"] pub neutral_radius: f32,
    #[doc = "沿中性层计算的折弯展开长度。"] pub bend_allowance: f32,
    #[doc = "外侧切线交点到切点的退距。"] pub outside_setback: f32,
    #[doc = "两侧外退距之和与折弯展开长度之差。"] pub bend_deduction: f32,
}

/// 沿线折弯输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchedBendError {
    #[doc = "输入包含非有限数值。"] NonFinite,
    #[doc = "折弯线长度不足以确定轴向。"] DegenerateLine,
    #[doc = "板材法向退化。"] DegenerateNormal,
    #[doc = "移动侧方向不满足板平面和折弯轴正交约束。"] InvalidMovingSide,
    #[doc = "折弯角为零或达到半周。"] InvalidAngle,
    #[doc = "板厚不是有限正数。"] InvalidThickness,
    #[doc = "内折弯半径为负数。"] InvalidRadius,
    #[doc = "K 因子不在闭区间 `[0, 1]` 内。"] InvalidKFactor,
}

impl fmt::Display for SketchedBendError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFinite => "折弯输入包含非有限数值",
            Self::DegenerateLine => "折弯线长度为零",
            Self::DegenerateNormal => "板材法向量退化",
            Self::InvalidMovingSide => "移动侧方向必须位于板平面内并垂直于折弯线",
            Self::InvalidAngle => "折弯角必须非零且绝对值小于 180 度",
            Self::InvalidThickness => "板厚必须大于零",
            Self::InvalidRadius => "内折弯半径不能为负数",
            Self::InvalidKFactor => "K 因子必须位于闭区间 [0, 1]",
        })
    }
}

/// 计算沿线折弯的中性层、平整切线和成形切线布局。
pub fn calculate_sketched_bend(
    input: SketchedBendInput,
    definition: SketchedBendDefinition,
) -> Result<SketchedBendLayout, SketchedBendError> {
    if !finite_point(input.bend_line_start)
        || !finite_point(input.bend_line_end)
        || !finite_point(input.sheet_normal)
        || !finite_point(input.moving_side_direction)
        || !definition.bend_angle_radians.is_finite()
        || !definition.inside_radius.is_finite()
        || !definition.thickness.is_finite()
        || !definition.k_factor.is_finite()
    {
        return Err(SketchedBendError::NonFinite);
    }
    let axis = unit(input.bend_line_end - input.bend_line_start)
        .ok_or(SketchedBendError::DegenerateLine)?;
    let normal = unit(input.sheet_normal).ok_or(SketchedBendError::DegenerateNormal)?;
    let moving = unit(input.moving_side_direction)
        .ok_or(SketchedBendError::InvalidMovingSide)?;
    if axis.dot(normal).abs() > TOLERANCE
        || moving.dot(normal).abs() > TOLERANCE
        || moving.dot(axis).abs() > TOLERANCE
    {
        return Err(SketchedBendError::InvalidMovingSide);
    }
    let angle = definition.bend_angle_radians;
    if angle.abs() <= TOLERANCE || angle.abs() >= core::f32::consts::PI - TOLERANCE {
        return Err(SketchedBendError::InvalidAngle);
    }
    if definition.thickness <= TOLERANCE {
        return Err(SketchedBendError::InvalidThickness);
    }
    if definition.inside_radius < 0.0 {
        return Err(SketchedBendError::InvalidRadius);
    }
    if !(0.0..=1.0).contains(&definition.k_factor) {
        return Err(SketchedBendError::InvalidKFactor);
    }

    let neutral_radius = definition.inside_radius + definition.k_factor * definition.thickness;
    let bend_allowance = neutral_radius * angle.abs();
    let fixed_offset = match definition.line_reference {
        BendLineReference::Center => -bend_allowance * 0.5,
        BendLineReference::FixedTangent => 0.0,
        BendLineReference::MovingTangent => -bend_allowance,
    };
    let fixed_start = input.bend_line_start + moving * fixed_offset;
    let fixed_end = input.bend_line_end + moving * fixed_offset;
    let moving_flat_start = fixed_start + moving * bend_allowance;
    let moving_flat_end = fixed_end + moving * bend_allowance;

    let fixed_radius = unit(moving.cross(axis) * angle.signum())
        .ok_or(SketchedBendError::InvalidMovingSide)?;
    let center_start = fixed_start - fixed_radius * neutral_radius;
    let center_end = fixed_end - fixed_radius * neutral_radius;
    let formed_radius = rotate_about_axis(fixed_radius, axis, angle);
    let moving_formed_start = center_start + formed_radius * neutral_radius;
    let moving_formed_end = center_end + formed_radius * neutral_radius;
    let formed_direction = rotate_about_axis(moving, axis, angle);
    let formed_normal = rotate_about_axis(normal, axis, angle);

    let half_angle = angle.abs() * 0.5;
    let outside_setback = (definition.inside_radius + definition.thickness) * half_angle.tan();
    let bend_deduction = 2.0 * outside_setback - bend_allowance;
    Ok(SketchedBendLayout {
        axis_direction: axis,
        fixed_tangent_start: fixed_start,
        fixed_tangent_end: fixed_end,
        moving_flat_tangent_start: moving_flat_start,
        moving_flat_tangent_end: moving_flat_end,
        bend_center_axis_start: center_start,
        bend_center_axis_end: center_end,
        moving_formed_tangent_start: moving_formed_start,
        moving_formed_tangent_end: moving_formed_end,
        formed_moving_direction: formed_direction,
        formed_moving_normal: formed_normal,
        neutral_radius,
        bend_allowance,
        outside_setback,
        bend_deduction,
    })
}

fn rotate_about_axis(value: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let cosine = angle.cos();
    let sine = angle.sin();
    value * cosine + axis.cross(value) * sine + axis * axis.dot(value) * (1.0 - cosine)
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length.is_finite() && length > TOLERANCE).then(|| value / length)
}

fn finite_point(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
