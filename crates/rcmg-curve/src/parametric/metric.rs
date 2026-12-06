//! 既有64段Simpson弧长与64种子/12步Newton投影；不是全局最近点证明。
use super::ParametricCurve;
use rcmg_core::XYZ;

impl ParametricCurve {
    /// 64段Simpson近似弧长（m）；无误差证书。
    pub fn length(&self) -> f32 {
        let (start, end) = self.domain();
        let steps = 64;
        let h = (end - start) / steps as f32;
        (0..=steps)
            .map(|index| {
                let weight = if index == 0 || index == steps {
                    1.0
                } else if index % 2 == 0 {
                    2.0
                } else {
                    4.0
                };
                weight * self.jet(start + index as f32 * h).first.length()
            })
            .sum::<f32>()
            * h.abs()
            / 3.0
    }

    /// 64种子/12步Newton的最近参数候选；不保证一般非凸曲线的全局最优。
    pub fn nearest_parameter(&self, target: XYZ<f32>) -> f32 {
        let (start, end) = self.domain();
        let mut best = start;
        let mut best_distance = f32::INFINITY;
        for index in 0..=64 {
            let parameter = start + (end - start) * index as f32 / 64.0;
            let delta = self.point_at(parameter) - target;
            let distance = delta.dot(delta);
            if distance < best_distance {
                best = parameter;
                best_distance = distance;
            }
        }
        for _ in 0..12 {
            let jet = self.jet(best);
            let delta = jet.point - target;
            let denominator = jet.first.dot(jet.first) + delta.dot(jet.second);
            if denominator.abs() <= 1.0e-9 {
                break;
            }
            let next = self.normalized_parameter(best - delta.dot(jet.first) / denominator);
            if (next - best).abs() <= 1.0e-6 {
                best = next;
                break;
            }
            best = next;
        }
        best
    }

    pub(super) fn normalized_parameter(&self, value: f32) -> f32 {
        let (start, end) = self.domain();
        match self {
            Self::Circle { .. } | Self::Ellipse { .. } | Self::BSpline { closed: true, .. } => {
                let span = end - start;
                if span.abs() <= 1.0e-8 {
                    start
                } else {
                    start + (value - start).rem_euclid(span)
                }
            }
            _ => value.clamp(start.min(end), start.max(end)),
        }
    }
}
