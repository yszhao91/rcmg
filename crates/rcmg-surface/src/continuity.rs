//! 与具体曲面实现解耦的边界 G0/G1/G2 连续性分析。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;

/// 一张曲面在边界采样点处的微分数据。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceBoundaryDifferential {
    /// 边界上的三维位置。
    pub point: XYZ<f32>,
    /// 沿边界参数增大方向的切向量。
    pub boundary_tangent: XYZ<f32>,
    /// 曲面单位法向；曲面朝向相反时允许整体反号。
    pub normal: XYZ<f32>,
    /// 垂直边界方向的法曲率向量，用于 G2 判定。
    pub cross_boundary_curvature: XYZ<f32>,
}

/// 一条开放或闭合曲面边界的有序微分轨迹。
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceBoundaryTrace {
    /// 沿边界有序排列的微分采样。
    pub samples: Vec<SurfaceBoundaryDifferential>,
    /// 闭合边界不要求两端重复同一点。
    pub closed: bool,
}

/// 连续性验收容差与重采样预算。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceContinuityOptions {
    /// G0 最大位置偏差。
    pub position_tolerance: f32,
    /// G1 最大切线或法线夹角，单位为弧度。
    pub angular_tolerance_radians: f32,
    /// G2 曲率向量绝对偏差。
    pub curvature_absolute_tolerance: f32,
    /// G2 相对偏差，以两侧较大曲率为基准。
    pub curvature_relative_tolerance: f32,
    /// 弧长重采样的最少点数。
    pub minimum_samples: usize,
    /// 防止异常输入造成二次复杂度失控的采样上限。
    pub maximum_samples: usize,
}

impl Default for SurfaceContinuityOptions {
    fn default() -> Self {
        Self {
            position_tolerance: 1.0e-5,
            angular_tolerance_radians: 1.0e-3,
            curvature_absolute_tolerance: 1.0e-4,
            curvature_relative_tolerance: 1.0e-3,
            minimum_samples: 17,
            maximum_samples: 1_025,
        }
    }
}

/// 两张曲面边界达到的最高几何连续性等级。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SurfaceContinuityLevel {
    /// 边界位置未在容差内重合。
    Discontinuous,
    /// 位置连续。
    G0,
    /// 切平面连续。
    G1,
    /// 跨边界法曲率连续。
    G2,
}

/// 一个对应采样位置的连续性误差。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceContinuitySample {
    /// 归一化弧长参数。
    pub parameter: f32,
    /// 两侧位置距离。
    pub position_error: f32,
    /// 边界切线的最小无向夹角。
    pub tangent_angle_radians: f32,
    /// 两侧曲面法线的最小无向夹角。
    pub normal_angle_radians: f32,
    /// 跨边界法曲率向量差。
    pub curvature_error: f32,
    /// 当前曲率容许误差。
    pub curvature_tolerance: f32,
}

/// 完整连续性分析报告。
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceContinuityReport {
    /// 达到的最高等级。
    pub achieved: SurfaceContinuityLevel,
    /// 第二条边是否经过方向反转。
    pub second_reversed: bool,
    /// 闭环情况下第二条边的循环偏移量。
    pub second_cyclic_offset: usize,
    /// 最大位置误差所在采样索引。
    pub worst_position_index: usize,
    /// 最大法线夹角所在采样索引。
    pub worst_normal_index: usize,
    /// 最大曲率误差比所在采样索引。
    pub worst_curvature_index: usize,
    /// 全部重采样误差。
    pub samples: Vec<SurfaceContinuitySample>,
}

/// 连续性输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceContinuityError {
    /// 容差或采样预算无效。
    InvalidOptions,
    /// 边界采样不足或包含非有限数据。
    InvalidTrace,
    /// 两条边一个闭合、一个开放，不能建立对应关系。
    TopologyMismatch,
    /// 边界总弧长退化。
    DegenerateBoundary,
}

impl fmt::Display for SurfaceContinuityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOptions => "曲面连续性分析选项无效",
            Self::InvalidTrace => "曲面边界微分轨迹无效",
            Self::TopologyMismatch => "两条曲面边界的开放/闭合拓扑不一致",
            Self::DegenerateBoundary => "曲面边界弧长退化",
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for SurfaceContinuityError {}

/// 按弧长建立边界对应并分析 G0、G1 和 G2 连续性。
pub fn analyze_surface_continuity(
    first: &SurfaceBoundaryTrace,
    second: &SurfaceBoundaryTrace,
    options: SurfaceContinuityOptions,
) -> Result<SurfaceContinuityReport, SurfaceContinuityError> {
    validate_options(options)?;
    validate_trace(first)?;
    validate_trace(second)?;
    if first.closed != second.closed {
        return Err(SurfaceContinuityError::TopologyMismatch);
    }
    let count = first
        .samples
        .len()
        .max(second.samples.len())
        .max(options.minimum_samples)
        .min(options.maximum_samples);
    let first_values = resample(first, count)?;
    let second_values = resample(second, count)?;
    let (second_values, reversed, offset) = align(&first_values, &second_values, first.closed);
    let mut samples = Vec::with_capacity(count);
    for index in 0..count {
        let a = first_values[index];
        let b = second_values[index];
        let curvature_scale = a
            .cross_boundary_curvature
            .length()
            .max(b.cross_boundary_curvature.length());
        let curvature_tolerance = options.curvature_absolute_tolerance
            + options.curvature_relative_tolerance * curvature_scale;
        samples.push(SurfaceContinuitySample {
            parameter: if first.closed {
                index as f32 / count as f32
            } else {
                index as f32 / (count - 1) as f32
            },
            position_error: (a.point - b.point).length(),
            tangent_angle_radians: unsigned_angle(a.boundary_tangent, b.boundary_tangent),
            normal_angle_radians: unsigned_angle(a.normal, b.normal),
            curvature_error: (a.cross_boundary_curvature - b.cross_boundary_curvature).length(),
            curvature_tolerance,
        });
    }
    let worst_position_index = maximum_index(&samples, |sample| sample.position_error);
    let worst_normal_index = maximum_index(&samples, |sample| {
        sample
            .normal_angle_radians
            .max(sample.tangent_angle_radians)
    });
    let worst_curvature_index = maximum_index(&samples, |sample| {
        sample.curvature_error / sample.curvature_tolerance.max(f32::EPSILON)
    });
    let g0 = samples
        .iter()
        .all(|sample| sample.position_error <= options.position_tolerance);
    let g1 = g0
        && samples.iter().all(|sample| {
            sample.tangent_angle_radians <= options.angular_tolerance_radians
                && sample.normal_angle_radians <= options.angular_tolerance_radians
        });
    let g2 = g1
        && samples
            .iter()
            .all(|sample| sample.curvature_error <= sample.curvature_tolerance);
    let achieved = if g2 {
        SurfaceContinuityLevel::G2
    } else if g1 {
        SurfaceContinuityLevel::G1
    } else if g0 {
        SurfaceContinuityLevel::G0
    } else {
        SurfaceContinuityLevel::Discontinuous
    };
    Ok(SurfaceContinuityReport {
        achieved,
        second_reversed: reversed,
        second_cyclic_offset: offset,
        worst_position_index,
        worst_normal_index,
        worst_curvature_index,
        samples,
    })
}

fn resample(
    trace: &SurfaceBoundaryTrace,
    count: usize,
) -> Result<Vec<SurfaceBoundaryDifferential>, SurfaceContinuityError> {
    let segment_count = if trace.closed {
        trace.samples.len()
    } else {
        trace.samples.len() - 1
    };
    let mut cumulative = Vec::with_capacity(segment_count + 1);
    cumulative.push(0.0);
    for index in 0..segment_count {
        let next = (index + 1) % trace.samples.len();
        cumulative.push(
            cumulative[index] + (trace.samples[next].point - trace.samples[index].point).length(),
        );
    }
    let total = *cumulative
        .last()
        .ok_or(SurfaceContinuityError::DegenerateBoundary)?;
    if !total.is_finite() || total <= f32::EPSILON {
        return Err(SurfaceContinuityError::DegenerateBoundary);
    }
    let mut result = Vec::with_capacity(count);
    for sample_index in 0..count {
        let fraction = if trace.closed {
            sample_index as f32 / count as f32
        } else {
            sample_index as f32 / (count - 1) as f32
        };
        let distance = total * fraction;
        let segment = cumulative
            .windows(2)
            .position(|span| distance <= span[1])
            .unwrap_or(segment_count - 1);
        let span = cumulative[segment + 1] - cumulative[segment];
        let local = if span <= f32::EPSILON {
            0.0
        } else {
            (distance - cumulative[segment]) / span
        };
        let next = (segment + 1) % trace.samples.len();
        result.push(interpolate(
            trace.samples[segment],
            trace.samples[next],
            local,
        )?);
    }
    Ok(result)
}

fn align(
    first: &[SurfaceBoundaryDifferential],
    second: &[SurfaceBoundaryDifferential],
    closed: bool,
) -> (Vec<SurfaceBoundaryDifferential>, bool, usize) {
    if !closed {
        let direct = (first[0].point - second[0].point).length()
            + (first[first.len() - 1].point - second[second.len() - 1].point).length();
        let reverse = (first[0].point - second[second.len() - 1].point).length()
            + (first[first.len() - 1].point - second[0].point).length();
        let mut values = second.to_vec();
        if reverse < direct {
            values.reverse();
            (values, true, 0)
        } else {
            (values, false, 0)
        }
    } else {
        let mut best = (f32::INFINITY, false, 0);
        for reversed in [false, true] {
            for offset in 0..second.len() {
                let error = (0..first.len())
                    .map(|index| {
                        let source = if reversed {
                            (offset + second.len() - index % second.len()) % second.len()
                        } else {
                            (offset + index) % second.len()
                        };
                        (first[index].point - second[source].point).length()
                    })
                    .sum::<f32>();
                if error < best.0 {
                    best = (error, reversed, offset);
                }
            }
        }
        let values = (0..second.len())
            .map(|index| {
                let source = if best.1 {
                    (best.2 + second.len() - index % second.len()) % second.len()
                } else {
                    (best.2 + index) % second.len()
                };
                second[source]
            })
            .collect();
        (values, best.1, best.2)
    }
}

fn interpolate(
    a: SurfaceBoundaryDifferential,
    b: SurfaceBoundaryDifferential,
    parameter: f32,
) -> Result<SurfaceBoundaryDifferential, SurfaceContinuityError> {
    let blend = |first: XYZ<f32>, second: XYZ<f32>| first + (second - first) * parameter;
    Ok(SurfaceBoundaryDifferential {
        point: blend(a.point, b.point),
        boundary_tangent: unit(blend(a.boundary_tangent, b.boundary_tangent))?,
        normal: unit(blend_or_flip(a.normal, b.normal, parameter))?,
        cross_boundary_curvature: blend(a.cross_boundary_curvature, b.cross_boundary_curvature),
    })
}

fn blend_or_flip(a: XYZ<f32>, mut b: XYZ<f32>, parameter: f32) -> XYZ<f32> {
    if a.dot(b) < 0.0 {
        b = -b;
    }
    a + (b - a) * parameter
}

fn unsigned_angle(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    unit(a)
        .ok()
        .zip(unit(b).ok())
        .map(|(left, right)| left.dot(right).abs().clamp(-1.0, 1.0).acos())
        .unwrap_or(core::f32::consts::PI)
}

fn maximum_index(
    samples: &[SurfaceContinuitySample],
    value: impl Fn(&SurfaceContinuitySample) -> f32,
) -> usize {
    samples
        .iter()
        .enumerate()
        .max_by(|left, right| value(left.1).total_cmp(&value(right.1)))
        .map(|item| item.0)
        .unwrap_or(0)
}

fn validate_options(options: SurfaceContinuityOptions) -> Result<(), SurfaceContinuityError> {
    if !options.position_tolerance.is_finite()
        || options.position_tolerance <= 0.0
        || !options.angular_tolerance_radians.is_finite()
        || options.angular_tolerance_radians <= 0.0
        || !options.curvature_absolute_tolerance.is_finite()
        || options.curvature_absolute_tolerance < 0.0
        || !options.curvature_relative_tolerance.is_finite()
        || options.curvature_relative_tolerance < 0.0
        || options.minimum_samples < 2
        || options.maximum_samples < options.minimum_samples
    {
        Err(SurfaceContinuityError::InvalidOptions)
    } else {
        Ok(())
    }
}

fn validate_trace(trace: &SurfaceBoundaryTrace) -> Result<(), SurfaceContinuityError> {
    if trace.samples.len() < if trace.closed { 3 } else { 2 }
        || trace.samples.iter().any(|sample| {
            !finite(sample.point)
                || !finite(sample.boundary_tangent)
                || !finite(sample.normal)
                || !finite(sample.cross_boundary_curvature)
                || sample.boundary_tangent.length() <= f32::EPSILON
                || sample.normal.length() <= f32::EPSILON
        })
    {
        Err(SurfaceContinuityError::InvalidTrace)
    } else {
        Ok(())
    }
}

fn unit(value: XYZ<f32>) -> Result<XYZ<f32>, SurfaceContinuityError> {
    let length = value.length();
    if length.is_finite() && length > f32::EPSILON {
        Ok(value / length)
    } else {
        Err(SurfaceContinuityError::InvalidTrace)
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
