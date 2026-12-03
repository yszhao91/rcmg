//! 弹簧-阻尼系统算法

use crate::Vec3;

/// 弹簧力计算
///
/// # 参数
///
/// - `position`: 当前位置
/// - `target`: 目标位置
/// - `stiffness`: 刚度系数（弹簧常数）
pub fn spring_force(position: Vec3, target: Vec3, stiffness: f32) -> Vec3 {
    (target - position) * stiffness
}

/// 阻尼力计算
pub fn damping_force(velocity: Vec3, damping: f32) -> Vec3 {
    -velocity * damping
}

/// 弹簧-阻尼系统更新
///
/// # 参数
///
/// - `position`: 当前位置
/// - `velocity`: 当前速度（会被修改）
/// - `target`: 目标位置
/// - `stiffness`: 刚度系数
/// - `damping`: 阻尼系数
/// - `mass`: 质量
/// - `dt`: 时间步长
///
/// # 返回
///
/// 新位置
pub fn spring_damper_update(
    position: Vec3,
    velocity: &mut Vec3,
    target: Vec3,
    stiffness: f32,
    damping: f32,
    mass: f32,
    dt: f32,
) -> Vec3 {
    let spring = spring_force(position, target, stiffness);
    let damp = damping_force(*velocity, damping);
    let acceleration = (spring + damp) / mass;

    *velocity += acceleration * dt;
    position + *velocity * dt
}

/// 临界阻尼系数计算
///
/// 返回使系统达到临界阻尼的阻尼系数
pub fn critical_damping(stiffness: f32, mass: f32) -> f32 {
    2.0 * (stiffness * mass).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spring_force() {
        let force = spring_force(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), 100.0);
        assert!((force.x - 100.0).abs() < 1e-5);
    }

    #[test]
    fn test_critical_damping() {
        let damping = critical_damping(100.0, 1.0);
        assert!((damping - 20.0).abs() < 1e-5);
    }
}
