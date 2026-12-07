//! 既有64段Simpson弧长与64种子/12步Newton投影；不是全局最近点证明。
use super::ParametricCurve;
use rcmg_core::{FloatScalar, XYZ};

impl<T: FloatScalar> ParametricCurve<T> {
    /// 64段Simpson近似弧长（m）；无误差证书。
    pub fn length(&self) -> T {
        let (start, end) = self.domain();
        let steps = 64;
        let h = (end - start) / T::from_f64(steps as f64);
        (0..=steps)
            .map(|index| {
                let weight = if index == 0 || index == steps {
                    T::ONE
                } else if index % 2 == 0 {
                    T::from_f64(2.0)
                } else {
                    T::from_f64(4.0)
                };
                weight
                    * super::numeric::length(self.jet(start + T::from_f64(index as f64) * h).first)
            })
            .fold(T::ZERO, |sum, value| sum + value)
            * h.abs()
            / T::from_f64(3.0)
    }

    /// 64种子/12步Newton的最近参数候选；不保证一般非凸曲线的全局最优。
    pub fn nearest_parameter(&self, target: XYZ<T>) -> T {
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

    pub(super) fn normalized_parameter(&self, value: T) -> T {
        let (start, end) = self.domain();
        match self {
            Self::Circle { .. } | Self::Ellipse { .. } | Self::BSpline { closed: true, .. } => {
                let span = end - start;
                if span == T::ZERO
                    || (T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS
                        && span.abs() <= T::from_f64(1.0e-8))
                {
                    start
                } else {
                    start + (value - start).rem_euclid(span)
                }
            }
            _ => value.clamp(start.min(end), start.max(end)),
        }
    }
}
