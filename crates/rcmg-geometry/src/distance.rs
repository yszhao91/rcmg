//! 距离计算模块
//!
//! 提供统一的距离计算接口。

use crate::{AABB, Capsule, Cone, Cylinder, OBB, Plane, Ray, Sphere, Torus, Triangle3};
use rcmg_core::{XY, XYZ};

/// 点到点的距离
#[inline]
pub fn point_to_point(p1: XYZ<f32>, p2: XYZ<f32>) -> f32 {
    (p2 - p1).length()
}

/// 点到平面的距离（有符号）
#[inline]
pub fn point_to_plane(point: XYZ<f32>, plane: &Plane) -> f32 {
    plane.distance_to_point(point)
}

/// 点到射线的距离
#[inline]
pub fn point_to_ray(point: XYZ<f32>, ray: &Ray) -> f32 {
    ray.distance_to_point(point)
}

/// 点到 AABB 的距离
#[inline]
pub fn point_to_aabb(point: XYZ<f32>, aabb: &AABB) -> f32 {
    aabb.distance(point)
}

/// 点到闭线段的距离；精确零长退化为点，复用唯一线段最近点核。
pub fn point_to_segment(point: XYZ<f32>, start: XYZ<f32>, end: XYZ<f32>) -> f32 {
    let point = crate::projection::wide(point);
    crate::segment_pair::closest_segment_pair(
        crate::projection::wide(start),
        crate::projection::wide(end),
        point,
        point,
    )
    .squared_distance
    .sqrt() as f32
}

/// 点到直线的距离（无限延伸）
pub fn point_to_line(point: XYZ<f32>, line_point: XYZ<f32>, line_dir: XYZ<f32>) -> f32 {
    let dir_normalized = line_dir.normalize();
    let to_point = point - line_point;
    let projection_length = to_point.dot(dir_normalized);
    let projection = line_point + dir_normalized * projection_length;
    (point - projection).length()
}

/// 点到三角形的距离；与投影及形体方法共用最近点核。
pub fn point_to_triangle(point: XYZ<f32>, triangle: &Triangle3) -> f32 {
    use crate::projection::wide;
    let triangle = Triangle3::new(
        crate::Point3::from_xyz(wide(triangle.a.inner)),
        crate::Point3::from_xyz(wide(triangle.b.inner)),
        crate::Point3::from_xyz(wide(triangle.c.inner)),
    );
    triangle.distance_to_point(&crate::Point3::from_xyz(wide(point))) as f32
}

/// 点到球面的距离（有符号，内部为负）
pub fn point_to_sphere(point: XYZ<f32>, sphere: &Sphere) -> f32 {
    (point - sphere.center.inner).length() - sphere.radius
}

/// 点到有限封闭圆柱表面的距离；包括两个端盖，内部取最近边界。
pub fn point_to_cylinder(point: XYZ<f32>, cylinder: &Cylinder) -> f32 {
    cylinder.distance_to_point(&crate::Point3::from_xyz(point))
}

/// 点到有限封闭圆锥表面的距离；在轴向截面求母线及底盘的真实最近点。
/// 圆锥沿 +Y，半径和高度须有限非负；零高度退化为圆盘，零半径退化为线段。
pub fn point_to_cone(point: XYZ<f32>, cone: &Cone) -> f32 {
    use crate::projection::wide;
    let rel = wide(point) - wide(cone.base_center);
    let radial = rel.x.hypot(rel.z);
    let query = XYZ::new(radial, rel.y, 0.0);
    let radius = f64::from(cone.base_radius);
    let height = f64::from(cone.height);
    let side = crate::segment_pair::closest_segment_pair(
        XYZ::new(radius, 0.0, 0.0),
        XYZ::new(0.0, height, 0.0),
        query,
        query,
    )
    .squared_distance;
    let base = (radial - radial.min(radius)).hypot(rel.y);
    side.sqrt().min(base) as f32
}

/// 点到圆环的距离
pub fn point_to_torus(point: XYZ<f32>, torus: &Torus) -> f32 {
    torus.signed_distance(point).abs()
}

/// 点到胶囊体的距离
pub fn point_to_capsule(point: XYZ<f32>, capsule: &Capsule) -> f32 {
    capsule.signed_distance(point).abs()
}

/// 点到 OBB 的距离
pub fn point_to_obb(point: XYZ<f32>, obb: &OBB) -> f32 {
    // 转换到 OBB 局部坐标系
    let local = point - obb.center.inner;
    let x_axis = obb.axes.x_axis;
    let y_axis = obb.axes.y_axis;
    let z_axis = obb.axes.z_axis;

    let x = local.dot(x_axis);
    let y = local.dot(y_axis);
    let z = local.dot(z_axis);

    // 计算到各轴的距离
    let dx = (x.abs() - obb.half_extents.x()).max(0.0);
    let dy = (y.abs() - obb.half_extents.y()).max(0.0);
    let dz = (z.abs() - obb.half_extents.z()).max(0.0);

    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// 线段到线段的最短距离
pub fn segment_to_segment(a1: XYZ<f32>, a2: XYZ<f32>, b1: XYZ<f32>, b2: XYZ<f32>) -> f32 {
    crate::segment_pair::closest_segment_pair(a1, a2, b1, b2)
        .squared_distance
        .sqrt()
}

/// 直线到直线的最短距离（无限延伸）
pub fn line_to_line(p1: XYZ<f32>, d1: XYZ<f32>, p2: XYZ<f32>, d2: XYZ<f32>) -> f32 {
    let d1_norm = d1.normalize();
    let d2_norm = d2.normalize();

    let cross = d1_norm.cross(d2_norm);
    let cross_len = cross.length();

    if cross_len < 1e-10 {
        // 平行或重合
        return point_to_line(p2, p1, d1_norm);
    }

    // 异面直线
    let w = p1 - p2;
    w.dot(cross).abs() / cross_len
}

/// 球到球的最短距离
pub fn sphere_to_sphere(s1: &Sphere, s2: &Sphere) -> f32 {
    let center_dist = (s1.center - s2.center).length();
    (center_dist - s1.radius - s2.radius).max(0.0)
}

/// AABB 到 AABB 的最短距离
pub fn aabb_to_aabb(a: &AABB, b: &AABB) -> f32 {
    let mut dist_sq = 0.0;

    for i in 0..3 {
        let a_min = a.min[i];
        let a_max = a.max[i];
        let b_min = b.min[i];
        let b_max = b.max[i];

        if a_max < b_min {
            let d = b_min - a_max;
            dist_sq += d * d;
        } else if b_max < a_min {
            let d = a_min - b_max;
            dist_sq += d * d;
        }
    }

    dist_sq.sqrt()
}

/// 2D 点到闭线段的距离；沿同一三维核作零 Z 投影。
pub fn point_to_segment_2d(point: XY<f32>, start: XY<f32>, end: XY<f32>) -> f32 {
    point_to_segment(
        XYZ::new(point.x, point.y, 0.0),
        XYZ::new(start.x, start.y, 0.0),
        XYZ::new(end.x, end.y, 0.0),
    )
}

#[cfg(test)]
mod tests;
