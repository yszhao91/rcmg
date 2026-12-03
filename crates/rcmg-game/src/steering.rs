//! 转向行为算法（Steering Behaviors）
//!
//! 用于 AI 角色的移动控制

use crate::Vec3;

/// 寻找目标（Seek）
pub fn seek(position: Vec3, target: Vec3, current_velocity: Vec3, max_speed: f32) -> Vec3 {
    let desired_velocity = (target - position).normalize() * max_speed;
    desired_velocity - current_velocity
}

/// 逃离目标（Flee）
pub fn flee(position: Vec3, threat: Vec3, current_velocity: Vec3, max_speed: f32) -> Vec3 {
    let desired_velocity = (position - threat).normalize() * max_speed;
    desired_velocity - current_velocity
}

/// 到达目标（Arrive）- 接近目标时减速
pub fn arrive(
    position: Vec3,
    target: Vec3,
    current_velocity: Vec3,
    max_speed: f32,
    slowing_distance: f32,
) -> Vec3 {
    let to_target = target - position;
    let distance = to_target.length();

    if distance < 0.001 {
        return -current_velocity;
    }

    let speed = if distance > slowing_distance {
        max_speed
    } else {
        max_speed * (distance / slowing_distance)
    };

    let desired_velocity = to_target.normalize() * speed;
    desired_velocity - current_velocity
}

/// 追逐目标（Pursue）- 预测目标未来位置
pub fn pursue(
    position: Vec3,
    velocity: Vec3,
    target_position: Vec3,
    target_velocity: Vec3,
    max_speed: f32,
    prediction_time: f32,
) -> Vec3 {
    let predicted_position = target_position + target_velocity * prediction_time;
    seek(position, predicted_position, velocity, max_speed)
}

/// 躲避目标（Evade）
pub fn evade(
    position: Vec3,
    velocity: Vec3,
    threat_position: Vec3,
    threat_velocity: Vec3,
    max_speed: f32,
    prediction_time: f32,
) -> Vec3 {
    let predicted_position = threat_position + threat_velocity * prediction_time;
    flee(position, predicted_position, velocity, max_speed)
}

/// 徘徊（Wander）- 随机游荡
pub fn wander(
    forward: Vec3,
    wander_angle: &mut f32,
    wander_distance: f32,
    wander_radius: f32,
    angle_change: f32,
) -> Vec3 {
    *wander_angle += angle_change;

    let circle_center = forward.normalize() * wander_distance;
    let displacement = Vec3::new(
        wander_radius * wander_angle.cos(),
        0.0,
        wander_radius * wander_angle.sin(),
    );

    circle_center + displacement
}

/// 路径跟随（Path Following）
pub fn follow_path(
    position: Vec3,
    velocity: Vec3,
    path: &[Vec3],
    current_index: &mut usize,
    path_radius: f32,
    max_speed: f32,
) -> Vec3 {
    if path.is_empty() {
        return Vec3::ZERO;
    }

    let target = path[*current_index];
    let distance = (target - position).length();

    if distance < path_radius {
        *current_index = (*current_index + 1).min(path.len() - 1);
    }

    seek(position, path[*current_index], velocity, max_speed)
}

/// 避障（Obstacle Avoidance）
pub fn avoid_obstacles(
    position: Vec3,
    velocity: Vec3,
    obstacles: &[(Vec3, f32)],
    detection_distance: f32,
    max_force: f32,
) -> Vec3 {
    let forward = velocity.normalize();
    let mut avoidance_force = Vec3::ZERO;

    for &(obstacle_pos, obstacle_radius) in obstacles {
        let to_obstacle = obstacle_pos - position;
        let forward_projection = to_obstacle.dot(forward);

        if forward_projection > 0.0 && forward_projection < detection_distance {
            let lateral_distance = (to_obstacle - forward * forward_projection).length();

            if lateral_distance < obstacle_radius {
                let avoidance_dir = (to_obstacle - forward * forward_projection).normalize();
                let strength = (1.0 - forward_projection / detection_distance) * max_force;
                avoidance_force += avoidance_dir * -strength;
            }
        }
    }

    avoidance_force
}

/// 分离（Separation）- 与邻居保持距离
pub fn separation(
    position: Vec3,
    neighbors: &[Vec3],
    separation_distance: f32,
    max_force: f32,
) -> Vec3 {
    let mut force = Vec3::ZERO;
    let mut count = 0;

    for &neighbor in neighbors {
        let to_neighbor = position - neighbor;
        let distance = to_neighbor.length();

        if distance > 0.0 && distance < separation_distance {
            force += to_neighbor.normalize() / distance;
            count += 1;
        }
    }

    if count > 0 {
        force /= count as f32;
        force = force.normalize() * max_force;
    }

    force
}

/// 聚集（Cohesion）- 向邻居中心移动
pub fn cohesion(
    position: Vec3,
    velocity: Vec3,
    neighbors: &[Vec3],
    neighbor_distance: f32,
    max_speed: f32,
) -> Vec3 {
    let mut center = Vec3::ZERO;
    let mut count = 0;

    for &neighbor in neighbors {
        let distance = (neighbor - position).length();
        if distance > 0.0 && distance < neighbor_distance {
            center += neighbor;
            count += 1;
        }
    }

    if count > 0 {
        center /= count as f32;
        seek(position, center, velocity, max_speed)
    } else {
        Vec3::ZERO
    }
}

/// 对齐（Alignment）- 与邻居速度对齐
pub fn alignment(
    velocity: Vec3,
    neighbor_velocities: &[Vec3],
    _neighbor_distance: f32,
    max_force: f32,
) -> Vec3 {
    let mut average_velocity = Vec3::ZERO;
    let mut count = 0;

    for &neighbor_vel in neighbor_velocities {
        average_velocity += neighbor_vel;
        count += 1;
    }

    if count > 0 {
        average_velocity /= count as f32;
        let desired_velocity = average_velocity.normalize() * velocity.length();
        let force = desired_velocity - velocity;
        let force_length = force.length();
        if force_length > max_force {
            force.normalize() * max_force
        } else {
            force
        }
    } else {
        Vec3::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seek() {
        let force = seek(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), Vec3::ZERO, 5.0);
        assert!(force.x > 0.0);
    }
}
