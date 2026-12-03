use crate::operations::Curve;
use alloc::vec::Vec;
use rcmg_core::FloatScalar;

/// 自适应采样（根据曲率）
pub(super) fn adaptive_sample_for_offset<T: FloatScalar>(
    curve: &dyn Curve<T>,
    distance: T,
    tolerance: T,
) -> Vec<T> {
    let (t_min, t_max) = curve.parameter_range();
    let mut samples = Vec::new();

    samples.push(t_min);

    let mut t = t_min;
    let min_step = (t_max - t_min) / T::from_f32(1000.0);
    let max_step = (t_max - t_min) / T::from_f32(10.0);

    while t < t_max {
        let tangent1 = curve.tangent(t);

        // 估计步长（基于曲率）
        let dt = estimate_step_size(curve, t, distance, tolerance, min_step, max_step);
        let t_next = (t + dt).min(t_max);

        let tangent2 = curve.tangent(t_next);

        // 检查切向量变化
        let angle_change = tangent1.dot(tangent2).acos();

        if angle_change > T::from_f32(0.1) {
            // 曲率较大，需要更密集采样
            let t_mid = (t + t_next) / T::from_f32(2.0);
            samples.push(t_mid);
        }

        samples.push(t_next);
        t = t_next;
    }

    samples
}

/// 估计采样步长
fn estimate_step_size<T: FloatScalar>(
    curve: &dyn Curve<T>,
    t: T,
    distance: T,
    tolerance: T,
    min_step: T,
    max_step: T,
) -> T {
    // 计算曲率（数值方法）
    let h = T::from_f32(1e-4);
    let tangent1 = curve.tangent(t);
    let tangent2 = curve.tangent(t + h);

    let curvature = (tangent2 - tangent1).length() / h;

    if curvature < T::from_f32(1e-6) {
        // 接近直线，使用最大步长
        return max_step;
    }

    // 根据曲率和偏移距离调整步长
    let radius = T::one() / curvature;
    let step = (tolerance / (distance / radius)).sqrt();

    step.clamp(min_step, max_step)
}
