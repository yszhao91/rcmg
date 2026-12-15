//! 既有 Simpson 弧长、有限圆弧解析投影与一般曲线数值投影。
use super::ParametricCurve;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_traits::DifferentiableScalar;

impl<T: DifferentiableScalar> ParametricCurve<T> {
    /// 64段Simpson弧长估计（m），复用Calculus求积；数值范围失败明确返回，不提供误差证书。
    pub fn length(
        &self,
    ) -> Result<T, rcmg_calculus::integrate::IntegrationError<core::convert::Infallible>> {
        crate::fixed_curve_length_with(
            self.domain(),
            rcmg_calculus::FixedRule::Simpson { intervals: 64 },
            65,
            |t| Ok(self.jet(t)),
        )
    }
}

impl<T: FloatScalar> ParametricCurve<T> {
    /// 有效圆弧用有界投影。其他表示和求解中的非圆中间态保留 64 种子、12 步 Newton 候选。
    pub fn nearest_parameter(&self, target: XYZ<T>) -> T {
        if let Self::CircularArc { .. } = self
            && let Ok(hit) = self.project_circular_arc(target)
        {
            return hit.parameter;
        }
        let (start, end) = self.domain();
        let mut best = start;
        let mut best_distance = T::ONE / T::ZERO;
        for index in 0..=64 {
            let parameter = start + (end - start) * T::from_f64(index as f64) / T::from_f64(64.0);
            let delta = self.point_at(parameter) - target;
            let distance = if T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS {
                delta.dot(delta)
            } else {
                super::numeric::length(delta)
            };
            if distance < best_distance {
                best = parameter;
                best_distance = distance;
            }
        }
        for _ in 0..12 {
            let jet = self.jet(best);
            let delta = jet.point - target;
            let step = if T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS {
                let denominator = jet.first.dot(jet.first) + delta.dot(jet.second);
                if denominator.abs() <= T::from_f64(1.0e-9) {
                    break;
                }
                delta.dot(jet.first) / denominator
            } else {
                // 所有空间量同尺度约去，阈值比较同量纲项，不把m²与固定常数比较。
                let scale = super::numeric::length(delta)
                    .max(super::numeric::length(jet.first))
                    .max(super::numeric::length(jet.second));
                if scale == T::ZERO {
                    break;
                }
                let d = delta / scale;
                let first = jet.first / scale;
                let second = jet.second / scale;
                let a = first.dot(first);
                let b = d.dot(second);
                let denominator = a + b;
                if denominator.abs() <= T::from_f64(16.0) * T::EPSILON * (a.abs() + b.abs()) {
                    break;
                }
                d.dot(first) / denominator
            };
            let next = self.normalized_parameter(best - step);
            let threshold = if T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS {
                T::from_f64(1.0e-6)
            } else {
                T::from_f64(16.0) * T::EPSILON * best.abs().max(next.abs()).max((end - start).abs())
            };
            if (next - best).abs() <= threshold {
                best = next;
                break;
            }
            best = next;
        }
        best
    }
}
