//! 有界左端点积分；参数是 p(t)=origin+direction*t，不偷偷归一化方向。
use crate::Vec3;

/// 光线积分拒绝原因；不会返回未完成积分作为正常结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RayMarchError {
    /// 光线原点/方向/路程非有限、负路程或零方向。
    InvalidRay,
    /// 步长非有限或不为正。
    InvalidStep,
    /// 所需采样次数超出额度。
    StepBudget,
    /// 采样位置超出 Vec3 的有限范围。
    PositionOverflow,
    /// 密度非有限或为负。
    InvalidDensity,
}

/// 累计密度并饱和到 1；方向保持原参数化，单位方向时 t 才表示世界长度。
///
/// max_distance 和 step_size 使用相同 t 单位，density_fn 返回每 t 单位密度。
/// 最后不足一步只积分剩余距离。旧入口默认最多 1,048,576 次采样。
/// # Panics
/// 无效参数、密度或超预算时明确 panic；需要处理错误时使用 try_ray_march。
pub fn ray_march<F: Fn(Vec3) -> f32>(
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
    step_size: f32,
    density_fn: F,
) -> f32 {
    try_ray_march(
        origin,
        direction,
        max_distance,
        step_size,
        1_048_576,
        density_fn,
    )
    .expect("体积积分失败；可失败输入请使用 try_ray_march")
}

/// 在显式 max_steps 次回调额度内积分。
/// 基本参数与步数额度在回调前校验；位置溢出和非法密度在实际采样时报告，
/// 此时之前的合法回调可能已经执行，返回错误不表示回调事务被回滚。
pub fn try_ray_march<F: Fn(Vec3) -> f32>(
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
    step_size: f32,
    max_steps: usize,
    density_fn: F,
) -> Result<f32, RayMarchError> {
    if !step_size.is_finite() || step_size <= 0.0 {
        return Err(RayMarchError::InvalidStep);
    }
    let p = [origin.x, origin.y, origin.z].map(f64::from);
    let d = [direction.x, direction.y, direction.z].map(f64::from);
    if p.iter().chain(d.iter()).any(|v| !v.is_finite())
        || d.iter().all(|v| *v == 0.0)
        || !max_distance.is_finite()
        || max_distance < 0.0
    {
        return Err(RayMarchError::InvalidRay);
    }
    let end = f64::from(max_distance);
    let step = f64::from(step_size);
    let count = (end / step).ceil();
    // f32 输入在 f64 中计算步数，拒绝超过 usize/预算或整数精确域的输入。
    if count > max_steps as f64 || count >= usize::MAX as f64 || count > (1u64 << 53) as f64 {
        return Err(RayMarchError::StepBudget);
    }
    let mut density = 0.0f64;
    for index in 0..count as usize {
        // 用整数步号乘法，避免 f32 累加因尺度变大而停止前进。
        let t = index as f64 * step;
        let interval = (end - t).min(step);
        if interval <= 0.0 {
            break;
        }
        let point: [f32; 3] = core::array::from_fn(|i| (p[i] + d[i] * t) as f32);
        if point.iter().any(|v| !v.is_finite()) {
            return Err(RayMarchError::PositionOverflow);
        }
        let value = density_fn(Vec3::new(point[0], point[1], point[2]));
        if !value.is_finite() || value < 0.0 {
            return Err(RayMarchError::InvalidDensity);
        }
        density += f64::from(value) * interval;
        if density >= 1.0 {
            return Ok(1.0);
        }
    }
    Ok(density as f32)
}
