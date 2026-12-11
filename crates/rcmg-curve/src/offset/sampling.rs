//! 有界原生参数采样；细分缓存端点和中点，不以固定最小步长推进。
use super::{OffsetCurve, OffsetDirection, OffsetError, OffsetOptions, OffsetSampling, evaluate};
use crate::{operations::Curve, scalar::is_finite};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ, reduction::norm};
use rcmg_geometry::segment_pair::closest_segment_pair;

#[derive(Clone, Copy)]
struct Sample<T> {
    t: T,
    point: XYZ<T>,
}
struct Sampler<'a, T: FloatScalar, C: Curve<T> + ?Sized, F, K> {
    curve: &'a C,
    distance: F,
    control: K,
    direction: OffsetDirection<T>,
    options: OffsetOptions<T>,
    output: OffsetCurve<T>,
}
impl<T: FloatScalar, C: Curve<T> + ?Sized, F: FnMut(T) -> T, K: FnMut(usize) -> bool>
    Sampler<'_, T, C, F, K>
{
    fn at(&mut self, t: T) -> Result<Sample<T>, OffsetError> {
        if self.output.evaluations >= self.options.max_evaluations {
            return Err(OffsetError::EvaluationBudget);
        }
        if !(self.control)(self.output.evaluations) {
            return Err(OffsetError::Cancelled);
        }
        self.output.evaluations += 1;
        Ok(Sample {
            t,
            point: evaluate::sample(self.curve, &mut self.distance, self.direction, t)?,
        })
    }
    fn push(&mut self, sample: Sample<T>) -> Result<(), OffsetError> {
        if self.output.points.len() >= self.options.max_output_points {
            return Err(OffsetError::PointBudget);
        }
        self.output
            .points
            .try_reserve(1)
            .map_err(|_| OffsetError::Allocation)?;
        self.output
            .parameters
            .try_reserve(1)
            .map_err(|_| OffsetError::Allocation)?;
        self.output.points.push(sample.point);
        self.output.parameters.push(sample.t);
        Ok(())
    }
    fn refine(
        &mut self,
        a: Sample<T>,
        middle: Sample<T>,
        b: Sample<T>,
        tolerance: T,
        depth: u8,
    ) -> Result<(), OffsetError> {
        let first = self.at(evaluate::midpoint(a.t, middle.t)?)?;
        let last = self.at(evaluate::midpoint(middle.t, b.t)?)?;
        let mut error = T::ZERO;
        for p in [first, middle, last] {
            // 原Geometry单一最近点核，空间弦差不能投影到XY计算。
            let pair = closest_segment_pair(p.point, p.point, a.point, b.point);
            let delta = pair.points[0] - pair.points[1];
            let distance = norm([delta.x, delta.y, delta.z].into_iter());
            if !is_finite(distance) {
                return Err(OffsetError::NumericRange);
            }
            error = error.max(distance);
        }
        // 样点最大值不是整段最大值；为样点间峰值保留一半请求误差预算。
        // 此裕量仍不是任意回调曲线的连续证书；不能据此宣称全区间认证。
        if error <= tolerance / T::from_f64(2.0) {
            self.output.max_sampled_deviation = Some(
                self.output
                    .max_sampled_deviation
                    .unwrap_or(T::ZERO)
                    .max(error),
            );
            self.push(b)
        } else if depth == 0 {
            Err(OffsetError::DepthLimit)
        } else {
            self.refine(a, first, middle, tolerance, depth - 1)?;
            self.refine(middle, last, b, tolerance, depth - 1)
        }
    }
}

/// 对借用曲线生成偏移点列，回调静态分派，不修改作者。
///
/// 距离、坐标和弦差同长度单位（Xor中为m），参数保留原域及方向。
/// control接收累计采样状态数，false取消；预算含全部面板和舍弃的探测样点。
/// 预算不界定回调内部成本、分配器字节或时间。失败不返回半成品。
/// Adaptive仅四分点弦差估计，不是任意曲线全区间证书，不消解自交或隐式闭合。
/// 净材料轮廓交由Topo::polygon，不能将点列当作已修复的实体边界。
///
/// ```
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use rcmg_core::XYZ;
/// use rcmg_curve::{QuadraticBezier, sample_offset_curve, OffsetOptions, OffsetSampling, OffsetDirection};
/// let curve=QuadraticBezier::new(XYZ::ZERO,XYZ::X,XYZ::X*2.0);
/// let result=sample_offset_curve(&curve, |_|0.25, OffsetDirection::CrossTangent(XYZ::Z),
///     OffsetOptions { sampling:OffsetSampling::Uniform { points:5 }, max_output_points:5, max_evaluations:5 }, |_|true)?;
/// assert_eq!(result.points.len(),5);
/// # Ok(()) }
/// ```
pub fn sample_offset_curve<T: FloatScalar, C: Curve<T> + ?Sized>(
    curve: &C,
    distance: impl FnMut(T) -> T,
    direction: OffsetDirection<T>,
    options: OffsetOptions<T>,
    control: impl FnMut(usize) -> bool,
) -> Result<OffsetCurve<T>, OffsetError> {
    let (start, end) = curve.parameter_range();
    if !is_finite(start) || !is_finite(end) || start == end {
        return Err(OffsetError::InvalidDomain);
    }
    let direction = match direction {
        OffsetDirection::CrossTangent(v) => OffsetDirection::CrossTangent(evaluate::unit(v)?),
        OffsetDirection::ProjectedReference(v) => {
            OffsetDirection::ProjectedReference(evaluate::unit(v)?)
        }
    };
    let intervals = match options.sampling {
        OffsetSampling::Uniform { points } => points
            .checked_sub(1)
            .filter(|&n| n >= 1)
            .ok_or(OffsetError::InvalidOptions)?,
        OffsetSampling::Adaptive {
            chord_tolerance,
            initial_segments,
            max_depth,
        } => {
            if !is_finite(chord_tolerance)
                || chord_tolerance <= T::ZERO
                || initial_segments == 0
                || max_depth > 64
            {
                return Err(OffsetError::InvalidOptions);
            }
            initial_segments
        }
    };
    let minimum = intervals.checked_add(1).ok_or(OffsetError::PointBudget)?;
    if minimum > options.max_output_points {
        return Err(OffsetError::PointBudget);
    }
    if minimum > options.max_evaluations {
        return Err(OffsetError::EvaluationBudget);
    }
    // usize仅转f64生成采样比例；超过整数精确域的选项明确拒绝。
    if intervals as u128 > (1_u128 << 53) {
        return Err(OffsetError::InvalidOptions);
    }
    let mut state = Sampler {
        curve,
        distance,
        control,
        direction,
        options,
        output: OffsetCurve {
            points: Vec::new(),
            parameters: Vec::new(),
            evaluations: 0,
            max_sampled_deviation: match options.sampling {
                OffsetSampling::Uniform { .. } => None,
                _ => Some(T::ZERO),
            },
        },
    };
    let mut first = state.at(start)?;
    state.push(first)?;
    for i in 1..=intervals {
        let t = evaluate::interpolate(start, end, T::from_f64(i as f64 / intervals as f64));
        if !is_finite(t) || (end > start && t <= first.t) || (end < start && t >= first.t) {
            return Err(OffsetError::NumericResolution);
        }
        let last = state.at(t)?;
        match options.sampling {
            OffsetSampling::Uniform { .. } => state.push(last)?,
            OffsetSampling::Adaptive {
                chord_tolerance,
                max_depth,
                ..
            } => {
                let middle = state.at(evaluate::midpoint(first.t, last.t)?)?;
                state.refine(first, middle, last, chord_tolerance, max_depth)?;
            }
        }
        first = last;
    }
    Ok(state.output)
}
