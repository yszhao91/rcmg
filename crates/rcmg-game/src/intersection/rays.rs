//! 射线与三角形及二次曲面的相交测试。

use crate::{Ray, Vec3};

/// 射线-三角形相交测试（Möller-Trumbore 算法）
///
/// # 参数
///
/// - `ray`: 射线
/// - `v0, v1, v2`: 三角形的三个顶点
///
/// # 返回
///
/// `Some(t)` 如果相交，其中 t 是射线参数（ray.origin + t * ray.direction）
/// `None` 如果不相交
///
/// # 示例
///
/// ```
/// use rcmg_game::intersection::*;
/// use rcmg_game::{Ray, Vec3};
///
/// let ray = Ray::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
/// let v0 = Vec3::new(-1.0, -1.0, 0.0);
/// let v1 = Vec3::new(1.0, -1.0, 0.0);
/// let v2 = Vec3::new(0.0, 1.0, 0.0);
///
/// let result = ray_triangle_intersection(&ray, v0, v1, v2);
/// assert!(result.is_some());
/// ```
pub fn ray_triangle_intersection(ray: &Ray, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    const EPSILON: f32 = 1e-8;

    let edge1 = v1 - v0;
    let edge2 = v2 - v0;

    let h = ray.direction.cross(edge2);
    let a = edge1.dot(h);

    if a.abs() < EPSILON {
        return None; // 射线平行于三角形
    }

    let f = 1.0 / a;
    let s = ray.origin - v0;
    let u = f * s.dot(h);

    if !(0.0..=1.0).contains(&u) {
        return None;
    }

    let q = s.cross(edge1);
    let v = f * ray.direction.dot(q);

    if v < 0.0 || u + v > 1.0 {
        return None;
    }

    let t = f * edge2.dot(q);

    if t > EPSILON {
        Some(t)
    } else {
        None
    }
}

/// 射线-圆柱相交测试
///
/// # 参数
///
/// - `ray`: 射线
/// - `cylinder_base`: 圆柱底面中心
/// - `cylinder_axis`: 圆柱轴向（单位向量）
/// - `cylinder_radius`: 圆柱半径
/// - `cylinder_height`: 圆柱高度
///
/// # 返回
///
/// `Some(t)` 如果相交，其中 t 是最近的交点参数
pub fn ray_cylinder_intersection(
    ray: &Ray,
    cylinder_base: Vec3,
    cylinder_axis: Vec3,
    cylinder_radius: f32,
    cylinder_height: f32,
) -> Option<f32> {
    let rc = ray.origin - cylinder_base;

    let n = ray.direction - cylinder_axis * ray.direction.dot(cylinder_axis);
    let o = rc - cylinder_axis * rc.dot(cylinder_axis);

    let a = n.dot(n);
    let b = 2.0 * o.dot(n);
    let c = o.dot(o) - cylinder_radius * cylinder_radius;

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let sqrt_d = discriminant.sqrt();
    let t1 = (-b - sqrt_d) / (2.0 * a);
    let t2 = (-b + sqrt_d) / (2.0 * a);

    let check_height = |t: f32| -> bool {
        let p = ray.origin + ray.direction * t;
        let h = (p - cylinder_base).dot(cylinder_axis);
        h >= 0.0 && h <= cylinder_height
    };

    if t1 > 0.0 && check_height(t1) {
        Some(t1)
    } else if t2 > 0.0 && check_height(t2) {
        Some(t2)
    } else {
        None
    }
}

/// 射线-胶囊体相交测试
///
/// # 参数
///
/// - `ray`: 射线
/// - `capsule_a`: 胶囊体线段起点
/// - `capsule_b`: 胶囊体线段终点
/// - `capsule_radius`: 胶囊体半径
pub fn ray_capsule_intersection(
    ray: &Ray,
    capsule_a: Vec3,
    capsule_b: Vec3,
    capsule_radius: f32,
) -> Option<f32> {
    let ab = capsule_b - capsule_a;
    let ao = ray.origin - capsule_a;

    let ab_dot_d = ab.dot(ray.direction);
    let ab_dot_ao = ab.dot(ao);
    let ab_dot_ab = ab.dot(ab);

    let m = ab_dot_d / ab_dot_ab;
    let n = ab_dot_ao / ab_dot_ab;

    let q = ray.direction - ab * m;
    let r = ao - ab * n;

    let a = q.dot(q);
    let b = 2.0 * q.dot(r);
    let c = r.dot(r) - capsule_radius * capsule_radius;

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let sqrt_d = discriminant.sqrt();
    let t1 = (-b - sqrt_d) / (2.0 * a);

    if t1 > 0.0 {
        let t = t1 - n / m;
        if t > 0.0 {
            let u = n + m * t;
            if (0.0..=1.0).contains(&u) {
                return Some(t);
            }
        }
    }

    None
}

/// 射线-椭球相交测试
///
/// # 参数
///
/// - `ray`: 射线
/// - `ellipsoid_center`: 椭球中心
/// - `ellipsoid_radii`: 椭球三个轴的半径 (rx, ry, rz)
pub fn ray_ellipsoid_intersection(
    ray: &Ray,
    ellipsoid_center: Vec3,
    ellipsoid_radii: Vec3,
) -> Option<f32> {
    let oc = ray.origin - ellipsoid_center;

    let dx = ray.direction.x / ellipsoid_radii.x;
    let dy = ray.direction.y / ellipsoid_radii.y;
    let dz = ray.direction.z / ellipsoid_radii.z;

    let ox = oc.x / ellipsoid_radii.x;
    let oy = oc.y / ellipsoid_radii.y;
    let oz = oc.z / ellipsoid_radii.z;

    let a = dx * dx + dy * dy + dz * dz;
    let b = 2.0 * (ox * dx + oy * dy + oz * dz);
    let c = ox * ox + oy * oy + oz * oz - 1.0;

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let sqrt_d = discriminant.sqrt();
    let t1 = (-b - sqrt_d) / (2.0 * a);
    let t2 = (-b + sqrt_d) / (2.0 * a);

    if t1 > 0.0 {
        Some(t1)
    } else if t2 > 0.0 {
        Some(t2)
    } else {
        None
    }
}

/// 射线-圆锥相交测试
///
/// # 参数
///
/// - `ray`: 射线
/// - `cone_apex`: 圆锥顶点
/// - `cone_axis`: 圆锥轴向（单位向量）
/// - `cone_angle`: 圆锥半角（弧度）
/// - `cone_height`: 圆锥高度
pub fn ray_cone_intersection(
    ray: &Ray,
    cone_apex: Vec3,
    cone_axis: Vec3,
    cone_angle: f32,
    cone_height: f32,
) -> Option<f32> {
    let co = ray.origin - cone_apex;

    let cos_angle = cone_angle.cos();
    let cos2 = cos_angle * cos_angle;

    let dv = ray.direction.dot(cone_axis);
    let co_v = co.dot(cone_axis);

    let a = dv * dv - cos2;
    let b = 2.0 * (dv * co_v - ray.direction.dot(co) * cos2);
    let c = co_v * co_v - co.dot(co) * cos2;

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let sqrt_d = discriminant.sqrt();
    let t1 = (-b - sqrt_d) / (2.0 * a);
    let t2 = (-b + sqrt_d) / (2.0 * a);

    let check_height = |t: f32| -> bool {
        let p = ray.origin + ray.direction * t;
        let h = (p - cone_apex).dot(cone_axis);
        h >= 0.0 && h <= cone_height
    };

    if t1 > 0.0 && check_height(t1) {
        Some(t1)
    } else if t2 > 0.0 && check_height(t2) {
        Some(t2)
    } else {
        None
    }
}
