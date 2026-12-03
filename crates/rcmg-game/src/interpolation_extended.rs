//! 扩展插值功能
//!
//! 补充专业游戏引擎常用的插值算法

use crate::{Quat, Vec3};

#[path = "interpolation_extended/curves.rs"]
mod curves;
pub use curves::{bezier_cubic, catmull_rom, hermite};

/// 平滑阻尼（SmoothDamp）
///
/// Unity 风格的平滑跟随，常用于相机跟随、UI 动画
///
/// # 参数
///
/// - `current`: 当前值
/// - `target`: 目标值
/// - `current_velocity`: 当前速度（会被修改）
/// - `smooth_time`: 平滑时间（到达目标约需的时间）
/// - `max_speed`: 最大速度（可选限制）
/// - `dt`: 时间步长
///
/// # 示例
///
/// ```
/// use rcmg_game::interpolation_extended::smooth_damp;
///
/// let mut velocity = 0.0;
/// let result = smooth_damp(0.0, 10.0, &mut velocity, 0.3, None, 0.016);
/// ```
pub fn smooth_damp(
    current: f32,
    target: f32,
    current_velocity: &mut f32,
    smooth_time: f32,
    max_speed: Option<f32>,
    dt: f32,
) -> f32 {
    let smooth_time = smooth_time.max(0.0001);
    let omega = 2.0 / smooth_time;
    let x = omega * dt;
    let exp = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);

    let mut change = current - target;
    let original_to = target;

    // 限制最大速度
    if let Some(max_speed) = max_speed {
        let max_change = max_speed * smooth_time;
        change = change.clamp(-max_change, max_change);
    }

    let target = current - change;
    let temp = (*current_velocity + omega * change) * dt;
    *current_velocity = (*current_velocity - omega * temp) * exp;

    let mut output = target + (change + temp) * exp;

    // 防止超调
    if (original_to - current > 0.0) == (output > original_to) {
        output = original_to;
        *current_velocity = (output - original_to) / dt;
    }

    output
}

/// 向量平滑阻尼
///
/// # 示例
///
/// ```
/// use rcmg_game::interpolation_extended::smooth_damp_vec3;
/// use rcmg_game::Vec3;
///
/// let mut velocity = Vec3::ZERO;
/// let result = smooth_damp_vec3(
///     Vec3::ZERO,
///     Vec3::new(10.0, 10.0, 10.0),
///     &mut velocity,
///     0.3,
///     None,
///     0.016,
/// );
/// ```
pub fn smooth_damp_vec3(
    current: Vec3,
    target: Vec3,
    current_velocity: &mut Vec3,
    smooth_time: f32,
    max_speed: Option<f32>,
    dt: f32,
) -> Vec3 {
    Vec3::new(
        smooth_damp(
            current.x,
            target.x,
            &mut current_velocity.x,
            smooth_time,
            max_speed,
            dt,
        ),
        smooth_damp(
            current.y,
            target.y,
            &mut current_velocity.y,
            smooth_time,
            max_speed,
            dt,
        ),
        smooth_damp(
            current.z,
            target.z,
            &mut current_velocity.z,
            smooth_time,
            max_speed,
            dt,
        ),
    )
}

/// 四元数平滑阻尼
///
/// 用于平滑旋转跟随
pub fn smooth_damp_quat(
    current: Quat,
    target: Quat,
    current_velocity: &mut Quat,
    smooth_time: f32,
    dt: f32,
) -> Quat {
    // 确保使用最短路径
    let mut target = target;
    let dot =
        current.x * target.x + current.y * target.y + current.z * target.z + current.w * target.w;
    if dot < 0.0 {
        target = Quat::from_xyzw(-target.x, -target.y, -target.z, -target.w);
    }

    let result = Quat::from_xyzw(
        smooth_damp(
            current.x,
            target.x,
            &mut current_velocity.x,
            smooth_time,
            None,
            dt,
        ),
        smooth_damp(
            current.y,
            target.y,
            &mut current_velocity.y,
            smooth_time,
            None,
            dt,
        ),
        smooth_damp(
            current.z,
            target.z,
            &mut current_velocity.z,
            smooth_time,
            None,
            dt,
        ),
        smooth_damp(
            current.w,
            target.w,
            &mut current_velocity.w,
            smooth_time,
            None,
            dt,
        ),
    );

    result.normalize()
}

/// 更多缓动函数（补充 interpolation.rs）
pub mod easing {
    /// 指数缓入
    pub fn expo_in(t: f32) -> f32 {
        if t == 0.0 {
            0.0
        } else {
            2.0_f32.powf(10.0 * (t - 1.0))
        }
    }

    /// 指数缓出
    pub fn expo_out(t: f32) -> f32 {
        if t == 1.0 {
            1.0
        } else {
            1.0 - 2.0_f32.powf(-10.0 * t)
        }
    }

    /// 弹性缓入
    pub fn elastic_in(t: f32) -> f32 {
        if t == 0.0 || t == 1.0 {
            t
        } else {
            let p = 0.3;
            let s = p / 4.0;
            let t = t - 1.0;
            -(2.0_f32.powf(10.0 * t) * ((t - s) * (2.0 * core::f32::consts::PI) / p).sin())
        }
    }

    /// 弹性缓出
    pub fn elastic_out(t: f32) -> f32 {
        if t == 0.0 || t == 1.0 {
            t
        } else {
            let p = 0.3;
            let s = p / 4.0;
            2.0_f32.powf(-10.0 * t) * ((t - s) * (2.0 * core::f32::consts::PI) / p).sin() + 1.0
        }
    }

    /// 回弹缓入
    pub fn back_in(t: f32) -> f32 {
        let s = 1.70158;
        t * t * ((s + 1.0) * t - s)
    }

    /// 回弹缓出
    pub fn back_out(t: f32) -> f32 {
        let s = 1.70158;
        let t = t - 1.0;
        t * t * ((s + 1.0) * t + s) + 1.0
    }

    /// 弹跳缓出
    pub fn bounce_out(t: f32) -> f32 {
        if t < 1.0 / 2.75 {
            7.5625 * t * t
        } else if t < 2.0 / 2.75 {
            let t = t - 1.5 / 2.75;
            7.5625 * t * t + 0.75
        } else if t < 2.5 / 2.75 {
            let t = t - 2.25 / 2.75;
            7.5625 * t * t + 0.9375
        } else {
            let t = t - 2.625 / 2.75;
            7.5625 * t * t + 0.984375
        }
    }

    /// 弹跳缓入
    pub fn bounce_in(t: f32) -> f32 {
        1.0 - bounce_out(1.0 - t)
    }
}

#[cfg(test)]
#[path = "interpolation_extended/tests.rs"]
mod tests;
