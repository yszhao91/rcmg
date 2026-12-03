//! 相交测试模块
//!
//! 提供统一的相交测试接口。

use crate::{AABB, Cone, Cylinder, OBB, Ray, Sphere, Triangle3};
use rcmg_core::XYZ;

/// 射线与 AABB 相交测试
///
/// 返回相交点的 t 值（如果相交）
#[inline]
pub fn ray_aabb(ray: &Ray, aabb: &AABB) -> Option<f32> {
    aabb.intersect_ray(ray.origin, ray.direction)
}

/// 两个 AABB 相交测试
#[inline]
pub fn aabb_aabb(aabb1: &AABB, aabb2: &AABB) -> bool {
    aabb1.intersects(aabb2)
}

mod plane;
pub use plane::{
    PlanePlaneError, PlanePlaneRelation, plane_plane, plane_plane_checked,
    plane_plane_equations_checked, ray_plane, segment_plane,
};

/// 射线与球体相交测试
///
/// 返回最近的相交点的 t 值（如果相交）
pub fn ray_sphere(ray: &Ray, sphere: &Sphere) -> Option<f32> {
    let center = sphere.center.inner;
    let oc = ray.origin - center;
    let a = ray.direction.dot(ray.direction);
    let b = 2.0 * oc.dot(ray.direction);
    let c = oc.dot(oc) - sphere.radius * sphere.radius;
    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let sqrt_d = discriminant.sqrt();
    let t1 = (-b - sqrt_d) / (2.0 * a);
    let t2 = (-b + sqrt_d) / (2.0 * a);

    // 返回最近的正 t 值
    if t1 >= 0.0 {
        Some(t1)
    } else if t2 >= 0.0 {
        Some(t2)
    } else {
        None
    }
}

/// 射线与三角形相交测试（Möller-Trumbore 算法）
///
/// 返回相交点的 t 值（如果相交）
pub fn ray_triangle(ray: &Ray, triangle: &Triangle3) -> Option<f32> {
    let a = triangle.a.inner;
    let b = triangle.b.inner;
    let c = triangle.c.inner;

    let edge1 = b - a;
    let edge2 = c - a;
    let h = ray.direction.cross(edge2);
    let det = edge1.dot(h);

    // 射线平行于三角形
    if det.abs() < 1e-8 {
        return None;
    }

    let inv_det = 1.0 / det;
    let s = ray.origin - a;
    let u = inv_det * s.dot(h);

    if !(0.0..=1.0).contains(&u) {
        return None;
    }

    let q = s.cross(edge1);
    let v = inv_det * ray.direction.dot(q);

    if v < 0.0 || u + v > 1.0 {
        return None;
    }

    let t = inv_det * edge2.dot(q);

    if t > 1e-8 { Some(t) } else { None }
}

/// 射线与圆柱相交测试
///
/// 返回最近的相交点的 t 值（如果相交）
pub fn ray_cylinder(ray: &Ray, cylinder: &Cylinder) -> Option<f32> {
    let base = cylinder.base.inner;
    let axis = XYZ::new(cylinder.axis.x(), cylinder.axis.y(), cylinder.axis.z());

    // 射线与无限圆柱相交
    let oc = ray.origin - base;
    let d_cross_axis = ray.direction.cross(axis);
    let oc_cross_axis = oc.cross(axis);

    let a = d_cross_axis.dot(d_cross_axis);
    let b = 2.0 * d_cross_axis.dot(oc_cross_axis);
    let c = oc_cross_axis.dot(oc_cross_axis) - cylinder.radius * cylinder.radius;

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let sqrt_d = discriminant.sqrt();
    let t1 = (-b - sqrt_d) / (2.0 * a);
    let t2 = (-b + sqrt_d) / (2.0 * a);

    // 检查相交点是否在圆柱高度范围内
    for &t in &[t1, t2] {
        if t >= 0.0 {
            let point = ray.point_at(t);
            let h = (point - base).dot(axis);
            if h >= 0.0 && h <= cylinder.height {
                return Some(t);
            }
        }
    }

    None
}

/// 射线与圆锥相交测试
///
/// 返回最近的相交点的 t 值（如果相交）
pub fn ray_cone(ray: &Ray, cone: &Cone) -> Option<f32> {
    let base = cone.base_center;
    let apex = cone.apex();
    let axis = (apex - base).normalize();
    let cos_angle = cone.half_angle().cos();
    let cos_angle_sq = cos_angle * cos_angle;

    let co = ray.origin - apex;
    let d_dot_axis = ray.direction.dot(axis);
    let co_dot_axis = co.dot(axis);

    let a = d_dot_axis * d_dot_axis - cos_angle_sq;
    let b = 2.0 * (d_dot_axis * co_dot_axis - ray.direction.dot(co) * cos_angle_sq);
    let c = co_dot_axis * co_dot_axis - co.dot(co) * cos_angle_sq;

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let sqrt_d = discriminant.sqrt();
    let t1 = (-b - sqrt_d) / (2.0 * a);
    let t2 = (-b + sqrt_d) / (2.0 * a);

    // 检查相交点是否在圆锥范围内
    for &t in &[t1, t2] {
        if t >= 0.0 {
            let point = ray.point_at(t);
            let h = (point - base).dot(axis);
            if h >= 0.0 && h <= cone.height {
                return Some(t);
            }
        }
    }

    None
}

/// 射线与 OBB 相交测试
///
/// 返回相交点的 t 值（如果相交）
pub fn ray_obb(ray: &Ray, obb: &OBB) -> Option<f32> {
    let center = obb.center.inner;
    let x_axis = obb.axes.x_axis;
    let y_axis = obb.axes.y_axis;
    let z_axis = obb.axes.z_axis;

    // 转换到 OBB 局部坐标系
    let delta = center - ray.origin;

    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;

    // 对每个轴进行平板相交测试
    for (axis, half_extent) in [
        (x_axis, obb.half_extents.x()),
        (y_axis, obb.half_extents.y()),
        (z_axis, obb.half_extents.z()),
    ] {
        let e = axis.dot(delta);
        let f = axis.dot(ray.direction);

        if f.abs() > 1e-8 {
            let mut t1 = (e + half_extent) / f;
            let mut t2 = (e - half_extent) / f;

            if t1 > t2 {
                core::mem::swap(&mut t1, &mut t2);
            }

            tmin = tmin.max(t1);
            tmax = tmax.min(t2);

            if tmin > tmax {
                return None;
            }
        } else if -e - half_extent > 0.0 || -e + half_extent < 0.0 {
            return None;
        }
    }

    if tmin >= 0.0 {
        Some(tmin)
    } else if tmax >= 0.0 {
        Some(tmax)
    } else {
        None
    }
}

/// 球体与球体相交测试
pub fn sphere_sphere(s1: &Sphere, s2: &Sphere) -> bool {
    let center_dist = (s1.center.inner - s2.center.inner).length();
    center_dist <= s1.radius + s2.radius
}

/// 球体与 AABB 相交测试
pub fn sphere_aabb(sphere: &Sphere, aabb: &AABB) -> bool {
    let center = sphere.center.inner;
    let closest = XYZ::new(
        center.x.clamp(aabb.min.x, aabb.max.x),
        center.y.clamp(aabb.min.y, aabb.max.y),
        center.z.clamp(aabb.min.z, aabb.max.z),
    );

    (center - closest).length_squared() <= sphere.radius * sphere.radius
}

/// 线段与球体相交测试
pub fn segment_sphere(start: XYZ<f32>, end: XYZ<f32>, sphere: &Sphere) -> bool {
    let center = sphere.center.inner;
    let d = end - start;
    let f = start - center;

    let a = d.dot(d);
    let b = 2.0 * f.dot(d);
    let c = f.dot(f) - sphere.radius * sphere.radius;

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return false;
    }

    let sqrt_d = discriminant.sqrt();
    let t1 = (-b - sqrt_d) / (2.0 * a);
    let t2 = (-b + sqrt_d) / (2.0 * a);

    (0.0..=1.0).contains(&t1) || (0.0..=1.0).contains(&t2) || (t1 < 0.0 && t2 > 1.0)
}

/// 线段与 AABB 相交测试
pub fn segment_aabb(start: XYZ<f32>, end: XYZ<f32>, aabb: &AABB) -> bool {
    let direction = end - start;
    let _ray = Ray::new(start, direction.normalize());

    if let Some(t) = aabb.intersect_ray(start, direction) {
        t <= direction.length()
    } else {
        false
    }
}

#[cfg(test)]
mod tests;
