//! 草图参考尺寸使用的稳健二维测量原语。

/// 二维坐标轴。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarAxis {
    /// 横向坐标。
    X,
    /// 纵向坐标。
    Y,
}

/// 尺寸测量失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasurementError {
    /// 输入包含 NaN 或无穷值。
    NonFiniteInput,
    /// 支撑直线长度小于容差。
    DegenerateLine,
    /// 圆弧半径或扫掠角无效。
    InvalidArc,
}

/// 计算两点欧氏距离。
pub fn distance_2d(a: [f32; 2], b: [f32; 2]) -> Result<f32, MeasurementError> {
    finite(&[a[0], a[1], b[0], b[1]])?;
    Ok(((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt())
}

/// 计算两点沿指定坐标轴的有符号距离。
pub fn axis_distance_2d(a: [f32; 2], b: [f32; 2], axis: PlanarAxis) -> Result<f32, MeasurementError> {
    finite(&[a[0], a[1], b[0], b[1]])?;
    Ok(match axis { PlanarAxis::X => b[0] - a[0], PlanarAxis::Y => b[1] - a[1] })
}

/// 计算点到无限支撑直线的无符号垂直距离。
pub fn point_line_distance_2d(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> Result<f32, MeasurementError> {
    finite(&[point[0], point[1], start[0], start[1], end[0], end[1]])?;
    let direction = [end[0] - start[0], end[1] - start[1]];
    let length = (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
    if length <= 1.0e-8 { return Err(MeasurementError::DegenerateLine); }
    let offset = [point[0] - start[0], point[1] - start[1]];
    Ok((offset[0] * direction[1] - offset[1] * direction[0]).abs() / length)
}

/// 计算两条有向直线的最小夹角，范围为 `[0, pi]`。
pub fn line_angle_2d(a0: [f32; 2], a1: [f32; 2], b0: [f32; 2], b1: [f32; 2]) -> Result<f32, MeasurementError> {
    finite(&[a0[0], a0[1], a1[0], a1[1], b0[0], b0[1], b1[0], b1[1]])?;
    let a = [a1[0] - a0[0], a1[1] - a0[1]];
    let b = [b1[0] - b0[0], b1[1] - b0[1]];
    let length_a = (a[0] * a[0] + a[1] * a[1]).sqrt();
    let length_b = (b[0] * b[0] + b[1] * b[1]).sqrt();
    if length_a <= 1.0e-8 || length_b <= 1.0e-8 { return Err(MeasurementError::DegenerateLine); }
    Ok(((a[0] * b[0] + a[1] * b[1]) / (length_a * length_b)).clamp(-1.0, 1.0).acos())
}

/// 根据半径和有符号扫掠角计算圆弧长度。
pub fn arc_length_2d(radius: f32, sweep_radians: f32) -> Result<f32, MeasurementError> {
    finite(&[radius, sweep_radians])?;
    if radius <= 1.0e-8 || sweep_radians.abs() <= 1.0e-8 { return Err(MeasurementError::InvalidArc); }
    Ok(radius * sweep_radians.abs())
}

/// 有向圆弧弓高（m）。扫角绝对值介于 0 与 2π rad 之间，优弧的弓高大于半径。
pub fn arc_sagitta_2d(radius_m: f32, sweep_radians: f32) -> Result<f32, MeasurementError> {
    finite(&[radius_m, sweep_radians])?;
    if radius_m <= 0. || sweep_radians == 0. || sweep_radians.abs() >= core::f32::consts::TAU {
        return Err(MeasurementError::InvalidArc);
    }
    let value = sagitta(radius_m, sweep_radians);
    finite(&[value])?;
    Ok(value)
}

/// 使用半角恒等式，避免小扫角直接相减损失有效数字。
pub(super) fn sagitta(radius_m: f32, sweep_radians: f32) -> f32 {
    let sin = (sweep_radians * 0.25).sin();
    radius_m * (2. * sin * sin)
}

fn finite(values: &[f32]) -> Result<(), MeasurementError> {
    if values.iter().all(|value| value.is_finite()) { Ok(()) } else { Err(MeasurementError::NonFiniteInput) }
}
