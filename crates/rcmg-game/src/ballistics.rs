//! 弹道学算法
//!
//! 提供抛物线弹道计算

use crate::Vec3;

/// 计算抛物线弹道位置
///
/// # 参数
///
/// - `start`: 起点
/// - `velocity`: 初速度
/// - `gravity`: 重力加速度（通常是 Vec3::new(0.0, -9.8, 0.0)）
/// - `time`: 时间
///
/// # 示例
///
/// ```
/// use rcmg_game::ballistics::projectile_position;
/// use rcmg_game::Vec3;
///
/// let pos = projectile_position(
///     Vec3::ZERO,
///     Vec3::new(10.0, 10.0, 0.0),
///     Vec3::new(0.0, -9.8, 0.0),
///     1.0,
/// );
/// ```
pub fn projectile_position(start: Vec3, velocity: Vec3, gravity: Vec3, time: f32) -> Vec3 {
    start + velocity * time + gravity * (0.5 * time * time)
}

/// 计算抛物线弹道速度
pub fn projectile_velocity(velocity: Vec3, gravity: Vec3, time: f32) -> Vec3 {
    velocity + gravity * time
}

/// 计算击中目标所需的初速度（忽略空气阻力）
///
/// # 返回
///
/// 如果目标可达，返回 Some(velocity)，否则返回 None
pub fn calculate_launch_velocity(
    start: Vec3,
    target: Vec3,
    gravity: Vec3,
    angle: f32,
) -> Option<Vec3> {
    let to_target = target - start;
    let horizontal_dist = Vec3::new(to_target.x, 0.0, to_target.z).length();
    let vertical_dist = to_target.y;

    let g = gravity.length();
    let tan_angle = angle.tan();
    let cos_angle = angle.cos();

    let numerator = g * horizontal_dist * horizontal_dist;
    let denominator = 2.0 * cos_angle * cos_angle * (horizontal_dist * tan_angle - vertical_dist);

    if denominator <= 0.0 {
        return None;
    }

    let speed = (numerator / denominator).sqrt();

    let horizontal_dir = Vec3::new(to_target.x, 0.0, to_target.z).normalize();
    let velocity = horizontal_dir * (speed * cos_angle) + Vec3::Y * (speed * angle.sin());

    Some(velocity)
}

/// 计算弹道的最高点
pub fn projectile_apex(start: Vec3, velocity: Vec3, gravity: Vec3) -> Vec3 {
    let time_to_apex = -velocity.dot(gravity.normalize()) / gravity.length();
    projectile_position(start, velocity, gravity, time_to_apex)
}

/// 计算弹道的飞行时间
pub fn projectile_flight_time(start: Vec3, velocity: Vec3, gravity: Vec3, ground_y: f32) -> f32 {
    let a = 0.5 * gravity.y;
    let b = velocity.y;
    let c = start.y - ground_y;

    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return 0.0;
    }

    let t1 = (-b + discriminant.sqrt()) / (2.0 * a);
    let t2 = (-b - discriminant.sqrt()) / (2.0 * a);

    t1.max(t2).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_projectile_position() {
        let pos = projectile_position(
            Vec3::ZERO,
            Vec3::new(10.0, 10.0, 0.0),
            Vec3::new(0.0, -9.8, 0.0),
            1.0,
        );
        assert!((pos.x - 10.0).abs() < 1e-5);
        assert!((pos.y - 5.1).abs() < 1e-5);
    }

    #[test]
    fn test_projectile_apex() {
        let start = Vec3::ZERO;
        let velocity = Vec3::new(0.0, 10.0, 0.0);
        let gravity = Vec3::new(0.0, -9.8, 0.0);

        let apex = projectile_apex(start, velocity, gravity);
        assert!(apex.y > 5.0);
    }
}
