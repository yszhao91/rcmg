//! 舍入后的真实差分节点；Hessian 沿同一 Jacobian 核复用。
use super::FiniteDifferenceError;

pub(super) fn perturbation(value: f64, delta: f64) -> Result<(f64, f64), FiniteDifferenceError> {
    let perturbed = value + delta;
    let distance = (perturbed - value).abs();
    if !perturbed.is_finite() || !distance.is_finite() {
        return Err(FiniteDifferenceError::StepOverflow);
    }
    if distance == 0.0 {
        return Err(FiniteDifferenceError::StepUnderflow);
    }
    Ok((perturbed, distance))
}

pub(super) fn central_derivative(base: f64, positive: f64, negative: f64, hp: f64, hm: f64) -> f64 {
    // 不等距三点二次插值：两侧割线分别按对侧距离加权，保二阶一致性。
    // 先缩放权重，避免 hp+hm 溢出；不能把不对称节点只替换成总跨度。
    let scale = hp.max(hm);
    let p = hp / scale;
    let m = hm / scale;
    let forward = (positive - base) / hp;
    let backward = (base - negative) / hm;
    forward * (m / (p + m)) + backward * (p / (p + m))
}
