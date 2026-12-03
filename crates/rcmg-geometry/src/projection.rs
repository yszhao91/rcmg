//! 投影和最近点计算模块
//!
//! 提供各种几何图元之间的投影和最近点计算功能

use crate::{AABB, Cylinder, OBB, Plane, Ray, Segment3, Sphere, Triangle3};
use rcmg_core::XYZ;
mod affine_line;
mod direction;
mod planar_relation;
mod projective_segment;
pub use affine_line::{PlanarLineRelationError, planar_line_parameterization_matches_f32};
pub(crate) use direction::{narrow, radial_direction, scaled_length, unit_or, wide};
pub use planar_relation::{
    PlanarParameterRelationError, PreparedPlanarParameterRelationsF32,
    certify_planar_line_within_f32, certify_planar_parameters_within_f32,
    certify_planar_point_within_f32,
};
pub use projective_segment::perspective_correct_segment_fraction;

/// 点投影到直线，方向无需单位化；精确零方向退化为原点。
pub fn project_point_to_line(
    point: XYZ<f32>,
    line_origin: XYZ<f32>,
    line_direction: XYZ<f32>,
) -> XYZ<f32> {
    let direction = wide(line_direction);
    let length_sq = direction.dot(direction);
    if length_sq == 0.0 {
        return line_origin;
    }
    let origin = wide(line_origin);
    narrow(origin + direction * ((wide(point) - origin).dot(direction) / length_sq))
}

/// 点投影到射线
pub fn project_point_to_ray(point: XYZ<f32>, ray: &Ray) -> XYZ<f32> {
    let v = point - ray.origin;
    let t = v.dot(ray.direction).max(0.0);
    ray.origin + ray.direction * t
}

/// 点投影到闭线段；与距离入口共用最近点核，零长线段返回端点。
pub fn project_point_to_segment(point: XYZ<f32>, segment: &Segment3) -> XYZ<f32> {
    let point = wide(point);
    narrow(
        crate::segment_pair::closest_segment_pair(
            wide(segment.start.inner),
            wide(segment.end.inner),
            point,
            point,
        )
        .points[0],
    )
}

/// 点投影到平面
pub fn project_point_to_plane(point: XYZ<f32>, plane: &Plane) -> XYZ<f32> {
    let dist = (point - plane.origin).dot(plane.normal);
    point - plane.normal * dist
}

/// 点投影到三角形；精确退化时回到边集合，与形体方法共用核。
pub fn project_point_to_triangle(point: XYZ<f32>, triangle: &Triangle3) -> XYZ<f32> {
    let triangle = Triangle3::new(
        crate::Point3::from_xyz(wide(triangle.a.inner)),
        crate::Point3::from_xyz(wide(triangle.b.inner)),
        crate::Point3::from_xyz(wide(triangle.c.inner)),
    );
    narrow(
        triangle
            .closest_point(&crate::Point3::from_xyz(wide(point)))
            .inner,
    )
}

/// 点投影到球面；球心的最近点不唯一，选择 +X 方向上的有效表面点。
pub fn project_point_to_sphere(point: XYZ<f32>, sphere: &Sphere) -> XYZ<f32> {
    let center = wide(sphere.center.inner);
    let dir = unit_or(wide(point) - center, XYZ::new(1.0, 0.0, 0.0));
    narrow(center + dir * f64::from(sphere.radius))
}

/// 点投影到 AABB
pub fn project_point_to_aabb(point: XYZ<f32>, aabb: &AABB) -> XYZ<f32> {
    XYZ::new(
        point.x.max(aabb.min.x).min(aabb.max.x),
        point.y.max(aabb.min.y).min(aabb.max.y),
        point.z.max(aabb.min.z).min(aabb.max.z),
    )
}

/// 点投影到 OBB
pub fn project_point_to_obb(point: XYZ<f32>, obb: &OBB) -> XYZ<f32> {
    let d = point - obb.center.inner;

    let mut result = obb.center.inner;

    let axes = [obb.axes.x_axis, obb.axes.y_axis, obb.axes.z_axis];
    let half_extents = [
        obb.half_extents.x(),
        obb.half_extents.y(),
        obb.half_extents.z(),
    ];

    for i in 0..3 {
        let axis = axes[i];
        let half_extent = half_extents[i];

        let dist = d.dot(axis);
        let clamped = dist.clamp(-half_extent, half_extent);

        result += axis * clamped;
    }

    result
}

/// 点投影到有限封闭圆柱的最近表面；两个端盖及非唯一轴上点沿形体核处理。
pub fn project_point_to_cylinder(point: XYZ<f32>, cylinder: &Cylinder) -> XYZ<f32> {
    let cylinder = Cylinder::new(
        crate::Point3::from_xyz(wide(cylinder.base.inner)),
        rcmg_core::Vec3::new(
            f64::from(cylinder.axis.x()),
            f64::from(cylinder.axis.y()),
            f64::from(cylinder.axis.z()),
        ),
        f64::from(cylinder.radius),
        f64::from(cylinder.height),
    );
    narrow(
        cylinder
            .closest_point(&crate::Point3::from_xyz(wide(point)))
            .inner,
    )
}

/// 直线到直线的最近点对
pub fn closest_points_line_line(
    origin1: XYZ<f32>,
    dir1: XYZ<f32>,
    origin2: XYZ<f32>,
    dir2: XYZ<f32>,
) -> (XYZ<f32>, XYZ<f32>) {
    let w = origin1 - origin2;
    let a = dir1.dot(dir1);
    let b = dir1.dot(dir2);
    let c = dir2.dot(dir2);
    let d = dir1.dot(w);
    let e = dir2.dot(w);

    let denom = a * c - b * b;

    let (t1, t2) = if denom.abs() < 1e-6 {
        // 平行
        (0.0, d / b)
    } else {
        ((b * e - c * d) / denom, (a * e - b * d) / denom)
    };

    let p1 = origin1 + dir1 * t1;
    let p2 = origin2 + dir2 * t2;

    (p1, p2)
}

/// 线段到线段的最近点对
pub fn closest_points_segment_segment(seg1: &Segment3, seg2: &Segment3) -> (XYZ<f32>, XYZ<f32>) {
    let pair = crate::segment_pair::closest_segment_pair(
        seg1.start.inner,
        seg1.end.inner,
        seg2.start.inner,
        seg2.end.inner,
    );
    (pair.points[0], pair.points[1])
}

/// 点到线段的最近点
pub fn closest_point_on_segment(point: XYZ<f32>, segment: &Segment3) -> XYZ<f32> {
    project_point_to_segment(point, segment)
}

/// 点到三角形的最近点
pub fn closest_point_on_triangle(point: XYZ<f32>, triangle: &Triangle3) -> XYZ<f32> {
    project_point_to_triangle(point, triangle)
}

/// 点到球面的最近点
pub fn closest_point_on_sphere(point: XYZ<f32>, sphere: &Sphere) -> XYZ<f32> {
    project_point_to_sphere(point, sphere)
}

/// 点到 AABB 的最近点
pub fn closest_point_on_aabb(point: XYZ<f32>, aabb: &AABB) -> XYZ<f32> {
    project_point_to_aabb(point, aabb)
}

#[cfg(test)]
mod tests;
