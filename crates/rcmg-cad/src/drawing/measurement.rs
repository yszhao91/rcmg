//! 与模型单位和 UI 无关的二维投影测量算法。

use core::fmt::{Display, Formatter};

/// 角度尺寸选择的圆周方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingAngularSweep {
    /// 返回不大于 180 度的夹角。
    Minor,
    /// 返回不小于 180 度的反角。
    Reflex,
}

/// 坐标尺寸测量轴。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingOrdinateAxis {
    /// 沿图纸 X 轴测量坐标差。
    X,
    /// 沿图纸 Y 轴测量坐标差。
    Y,
}

/// 投影测量输入无效或退化。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawingMeasurementError {
    /// 可供机器处理的稳定错误码。
    pub code: &'static str,
    /// 面向用户的静态错误说明。
    pub message: &'static str,
}

impl Display for DrawingMeasurementError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for DrawingMeasurementError {}

/// 测量纸面投影距离并还原为模型长度。
pub fn measure_projected_distance(
    first: [f32; 2],
    second: [f32; 2],
    view_scale: f32,
) -> Result<f32, DrawingMeasurementError> {
    validate_point(first)?;
    validate_point(second)?;
    validate_scale(view_scale)?;
    Ok(length(sub(second, first)) / view_scale)
}

/// 测量两条投影射线的夹角，结果单位为度。
pub fn measure_projected_angle(
    vertex: [f32; 2],
    first_ray: [f32; 2],
    second_ray: [f32; 2],
    sweep: DrawingAngularSweep,
) -> Result<f32, DrawingMeasurementError> {
    validate_point(vertex)?;
    validate_point(first_ray)?;
    validate_point(second_ray)?;
    let first = sub(first_ray, vertex);
    let second = sub(second_ray, vertex);
    let denominator = length(first) * length(second);
    if denominator <= f32::EPSILON {
        return Err(error("drawing.measurement.degenerate_ray", "角度尺寸射线长度必须大于零"));
    }
    let minor = (dot(first, second) / denominator).clamp(-1.0, 1.0).acos().to_degrees();
    Ok(match sweep {
        DrawingAngularSweep::Minor => minor,
        DrawingAngularSweep::Reflex => 360.0 - minor,
    })
}

/// 测量投影圆的半径并还原为模型长度。
pub fn measure_projected_radius(
    center: [f32; 2],
    edge: [f32; 2],
    view_scale: f32,
) -> Result<f32, DrawingMeasurementError> {
    let radius = measure_projected_distance(center, edge, view_scale)?;
    if radius <= f32::EPSILON {
        return Err(error("drawing.measurement.degenerate_circle", "半径尺寸圆必须非退化"));
    }
    Ok(radius)
}

/// 测量相对基准的有符号坐标并还原为模型长度。
pub fn measure_projected_ordinate(
    origin: [f32; 2],
    target: [f32; 2],
    axis: DrawingOrdinateAxis,
    view_scale: f32,
) -> Result<f32, DrawingMeasurementError> {
    validate_point(origin)?;
    validate_point(target)?;
    validate_scale(view_scale)?;
    let index = match axis { DrawingOrdinateAxis::X => 0, DrawingOrdinateAxis::Y => 1 };
    Ok((target[index] - origin[index]) / view_scale)
}

fn validate_point(point: [f32; 2]) -> Result<(), DrawingMeasurementError> {
    if point.iter().all(|value| value.is_finite()) { Ok(()) }
    else { Err(error("drawing.measurement.non_finite_point", "测量点必须为有限数")) }
}

fn validate_scale(scale: f32) -> Result<(), DrawingMeasurementError> {
    if scale.is_finite() && scale > 0.0 { Ok(()) }
    else { Err(error("drawing.measurement.invalid_scale", "工程图视图比例必须为有限正数")) }
}

fn error(code: &'static str, message: &'static str) -> DrawingMeasurementError {
    DrawingMeasurementError { code, message }
}
fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] { [a[0] - b[0], a[1] - b[1]] }
fn dot(a: [f32; 2], b: [f32; 2]) -> f32 { a[0] * b[0] + a[1] * b[1] }
fn length(value: [f32; 2]) -> f32 { dot(value, value).sqrt() }
