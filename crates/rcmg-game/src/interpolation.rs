//! 动画插值模块
//!
//! 提供常用的插值函数，用于动画和过渡效果。

use crate::{Quat, Vec3};

/// 线性插值（Linear Interpolation）
///
/// # 示例
///
/// ```
/// use rcmg_game::interpolation::lerp;
///
/// let result = lerp(0.0, 10.0, 0.5);
/// assert!((result - 5.0).abs() < 1e-5);
/// ```
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 向量线性插值
///
/// # 示例
///
/// ```
/// use rcmg_game::interpolation::lerp_vec3;
/// use rcmg_game::Vec3;
///
/// let a = Vec3::ZERO;
/// let b = Vec3::new(10.0, 10.0, 10.0);
/// let result = lerp_vec3(a, b, 0.5);
/// assert!((result.x - 5.0).abs() < 1e-5);
/// ```
#[inline]
pub fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    rcmg_curve::interpolation::linear(a, b, t)
}

/// 球面线性插值（Spherical Linear Interpolation）
///
/// 用于四元数插值，保持旋转的恒定角速度
///
/// # 示例
///
/// ```
/// use rcmg_game::interpolation::slerp;
/// use rcmg_game::Quat;
///
/// let a = Quat::IDENTITY;
/// let b = Quat::from_axis_angle(rcmg_game::Vec3::Y, std::f32::consts::FRAC_PI_2);
/// let result = slerp(a, b, 0.5);
/// ```
pub fn slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let mut dot = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w;

    // 如果点积为负，取反以选择最短路径
    let b = if dot < 0.0 {
        dot = -dot;
        Quat::from_xyzw(-b.x, -b.y, -b.z, -b.w)
    } else {
        b
    };

    const EPSILON: f32 = 1e-6;

    // 如果四元数非常接近，使用线性插值
    if dot > 1.0 - EPSILON {
        return Quat::from_xyzw(
            lerp(a.x, b.x, t),
            lerp(a.y, b.y, t),
            lerp(a.z, b.z, t),
            lerp(a.w, b.w, t),
        )
        .normalize();
    }

    // 球面插值
    let theta = dot.acos();
    let sin_theta = theta.sin();

    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;

    Quat::from_xyzw(
        a.x * wa + b.x * wb,
        a.y * wa + b.y * wb,
        a.z * wa + b.z * wb,
        a.w * wa + b.w * wb,
    )
}

/// 缓动函数类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EaseType {
    /// 线性
    Linear,
    /// 二次缓入
    QuadIn,
    /// 二次缓出
    QuadOut,
    /// 二次缓入缓出
    QuadInOut,
    /// 三次缓入
    CubicIn,
    /// 三次缓出
    CubicOut,
    /// 三次缓入缓出
    CubicInOut,
}

/// 缓动函数
///
/// # 参数
///
/// - `t`: 时间参数 [0, 1]
/// - `ease_type`: 缓动类型
///
/// # 示例
///
/// ```
/// use rcmg_game::interpolation::{ease, EaseType};
///
/// let result = ease(0.5, EaseType::QuadIn);
/// assert!((result - 0.25).abs() < 1e-5);
/// ```
pub fn ease(t: f32, ease_type: EaseType) -> f32 {
    let t = t.clamp(0.0, 1.0);

    match ease_type {
        EaseType::Linear => t,
        EaseType::QuadIn => t * t,
        EaseType::QuadOut => t * (2.0 - t),
        EaseType::QuadInOut => {
            if t < 0.5 {
                2.0 * t * t
            } else {
                -1.0 + (4.0 - 2.0 * t) * t
            }
        }
        EaseType::CubicIn => t * t * t,
        EaseType::CubicOut => {
            let t = t - 1.0;
            t * t * t + 1.0
        }
        EaseType::CubicInOut => {
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                let t = 2.0 * t - 2.0;
                1.0 + t * t * t / 2.0
            }
        }
    }
}

/// 弹簧阻尼插值
///
/// 模拟弹簧-阻尼系统的运动
///
/// # 参数
///
/// - `current`: 当前值
/// - `target`: 目标值
/// - `velocity`: 当前速度（会被修改）
/// - `damping`: 阻尼系数（0-1，越大越快停止）
/// - `stiffness`: 刚度系数（越大弹簧越硬）
/// - `dt`: 时间步长
///
/// # 示例
///
/// ```
/// use rcmg_game::interpolation::spring_damper;
///
/// let mut velocity = 0.0;
/// let result = spring_damper(0.0, 10.0, &mut velocity, 0.5, 100.0, 0.016);
/// ```
pub fn spring_damper(
    current: f32,
    target: f32,
    velocity: &mut f32,
    damping: f32,
    stiffness: f32,
    dt: f32,
) -> f32 {
    let force = (target - current) * stiffness - *velocity * damping;
    *velocity += force * dt;
    current + *velocity * dt
}

/// 向量弹簧阻尼插值
///
/// # 示例
///
/// ```
/// use rcmg_game::interpolation::spring_damper_vec3;
/// use rcmg_game::Vec3;
///
/// let mut velocity = Vec3::ZERO;
/// let result = spring_damper_vec3(
///     Vec3::ZERO,
///     Vec3::new(10.0, 10.0, 10.0),
///     &mut velocity,
///     0.5,
///     100.0,
///     0.016,
/// );
/// ```
pub fn spring_damper_vec3(
    current: Vec3,
    target: Vec3,
    velocity: &mut Vec3,
    damping: f32,
    stiffness: f32,
    dt: f32,
) -> Vec3 {
    Vec3::new(
        spring_damper(current.x, target.x, &mut velocity.x, damping, stiffness, dt),
        spring_damper(current.y, target.y, &mut velocity.y, damping, stiffness, dt),
        spring_damper(current.z, target.z, &mut velocity.z, damping, stiffness, dt),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lerp() {
        assert!((lerp(0.0, 10.0, 0.0) - 0.0).abs() < 1e-5);
        assert!((lerp(0.0, 10.0, 0.5) - 5.0).abs() < 1e-5);
        assert!((lerp(0.0, 10.0, 1.0) - 10.0).abs() < 1e-5);
    }

    #[test]
    fn test_lerp_vec3() {
        let a = Vec3::ZERO;
        let b = Vec3::new(10.0, 10.0, 10.0);

        let result = lerp_vec3(a, b, 0.5);
        assert!((result.x - 5.0).abs() < 1e-5);
        assert!((result.y - 5.0).abs() < 1e-5);
        assert!((result.z - 5.0).abs() < 1e-5);
    }

    #[test]
    fn test_slerp() {
        let a = Quat::IDENTITY;
        let b = Quat::from_axis_angle(Vec3::Y, std::f32::consts::FRAC_PI_2);

        let result = slerp(a, b, 0.5);
        assert!((result.length() - 1.0).abs() < 1e-5); // 单位四元数
    }

    #[test]
    fn test_ease_linear() {
        assert!((ease(0.5, EaseType::Linear) - 0.5).abs() < 1e-5);
    }

    #[test]
    fn test_ease_quad_in() {
        assert!((ease(0.5, EaseType::QuadIn) - 0.25).abs() < 1e-5);
    }

    #[test]
    fn test_ease_quad_out() {
        assert!((ease(0.5, EaseType::QuadOut) - 0.75).abs() < 1e-5);
    }

    #[test]
    fn test_spring_damper() {
        let mut velocity = 0.0;
        let result = spring_damper(0.0, 10.0, &mut velocity, 0.5, 100.0, 0.016);
        assert!(result > 0.0); // 应该向目标移动
        assert!(velocity > 0.0); // 速度应该增加
    }

    #[test]
    fn test_spring_damper_vec3() {
        let mut velocity = Vec3::ZERO;
        let result = spring_damper_vec3(
            Vec3::ZERO,
            Vec3::new(10.0, 10.0, 10.0),
            &mut velocity,
            0.5,
            100.0,
            0.016,
        );
        assert!(result.x > 0.0);
        assert!(velocity.x > 0.0);
    }
}
