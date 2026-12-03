//! 球体平移 CCD；维持原公共入口与首次接触合同。
use super::TimeOfImpact;
use rcmg_core::XYZ;

/// 球体在归一化时间 [0, 1] 内做匀速平移，与另一球体的首次接触。
///
/// 初始接触/重叠统一返回 t=0；任意接触时刻同心（含零半径相遇）的法向
/// 不唯一，统一约定取 +X，不从零向量归一化。
/// 输入半径非负，位置和速度使用相同空间单位，速度表示这一时间段的位移。
///
/// # Example
///
/// ```
/// use rcmg_collision::ccd::sphere_sphere_ccd;
/// use rcmg_core::XYZ;
///
/// let center_a = XYZ::new(0.0, 0.0, 0.0);
/// let velocity_a = XYZ::new(10.0, 0.0, 0.0);
/// let radius_a = 1.0;
///
/// let center_b = XYZ::new(5.0, 0.0, 0.0);
/// let velocity_b = XYZ::new(0.0, 0.0, 0.0);
/// let radius_b = 1.0;
///
/// let result = sphere_sphere_ccd(center_a, velocity_a, radius_a, center_b, velocity_b, radius_b);
/// assert!(result.has_collision);
/// assert!(result.toi < 1.0);
/// ```
pub fn sphere_sphere_ccd(
    center_a: XYZ<f32>,
    velocity_a: XYZ<f32>,
    radius_a: f32,
    center_b: XYZ<f32>,
    velocity_b: XYZ<f32>,
    radius_b: f32,
) -> TimeOfImpact {
    // 先判初始状态，不能把重叠后的离开根当成首次接触。f32 输入提升后计算
    // 初始距离，避免平方上溢/下溢把可表示的小间隙或大坐标误判成重叠。
    let (initial_distance, initial_normal) = separation(center_a, center_b);
    if initial_distance <= f64::from(radius_a) + f64::from(radius_b) {
        return TimeOfImpact::collision(0.0, center_a + initial_normal * radius_a, initial_normal);
    }
    // Relative velocity
    let rel_vel = velocity_a - velocity_b;
    let rel_vel_len_sq = rel_vel.length_squared();

    // 初始已分离且没有相对运动时，整段都保持分离。
    if rel_vel_len_sq == 0.0 {
        return TimeOfImpact::no_collision();
    }

    // Solve quadratic equation for time of impact
    // ||center_a + t * velocity_a - (center_b + t * velocity_b)|| = radius_a + radius_b
    // ||delta + t * rel_vel|| = sum_radii

    let delta = center_a - center_b;
    let sum_radii = radius_a + radius_b;

    let a = rel_vel_len_sq;
    let b = 2.0 * delta.dot(rel_vel);
    let c = delta.length_squared() - sum_radii * sum_radii;

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return TimeOfImpact::no_collision();
    }

    let sqrt_disc = discriminant.sqrt();
    let t1 = (-b - sqrt_disc) / (2.0 * a);
    let t2 = (-b + sqrt_disc) / (2.0 * a);

    // Take earliest valid time in [0, 1]
    let toi = if (0.0..=1.0).contains(&t1) {
        t1
    } else if (0.0..=1.0).contains(&t2) {
        t2
    } else {
        return TimeOfImpact::no_collision();
    };

    // Compute contact point and normal at TOI
    let pos_a = center_a + velocity_a * toi;
    let pos_b = center_b + velocity_b * toi;
    let (_, normal) = separation(pos_a, pos_b);
    let contact = pos_a + normal * radius_a;

    TimeOfImpact::collision(toi, contact, normal)
}

/// 初始/未来接触复用同一距离与方向规则；非唯一方向只在两中心确实重合时选定。
fn separation(center_a: XYZ<f32>, center_b: XYZ<f32>) -> (f64, XYZ<f32>) {
    let delta = XYZ::new(
        f64::from(center_b.x) - f64::from(center_a.x),
        f64::from(center_b.y) - f64::from(center_a.y),
        f64::from(center_b.z) - f64::from(center_a.z),
    );
    let distance = delta.length();
    let normal = if distance == 0.0 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(
            (delta.x / distance) as f32,
            (delta.y / distance) as f32,
            (delta.z / distance) as f32,
        )
    };
    (distance, normal)
}
