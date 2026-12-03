//! B-Rep 拾取的局部精确几何复核。

use rcmg_core::XYZ;
use rcmg_geometry::{AABB, ConvexVolume};

pub(super) fn bounds(points: impl IntoIterator<Item = XYZ<f32>>, expansion: f32) -> Option<AABB> {
    let mut points = points.into_iter();
    let first = points.next()?;
    let mut minimum = first;
    let mut maximum = first;
    for point in points {
        minimum.x = minimum.x.min(point.x);
        minimum.y = minimum.y.min(point.y);
        minimum.z = minimum.z.min(point.z);
        maximum.x = maximum.x.max(point.x);
        maximum.y = maximum.y.max(point.y);
        maximum.z = maximum.z.max(point.z);
    }
    let offset = XYZ::new(expansion, expansion, expansion);
    Some(AABB::from_min_max(minimum - offset, maximum + offset))
}

pub(super) fn point_ray(
    point: XYZ<f32>,
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    maximum: f32,
) -> (f32, f32, XYZ<f32>) {
    let distance = (point - origin).dot(direction).clamp(0.0, maximum);
    let on_ray = origin + direction * distance;
    (distance, (point - on_ray).length(), point)
}

pub(super) fn segment_ray(
    start: XYZ<f32>,
    end: XYZ<f32>,
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    maximum: f32,
) -> (f32, f32, XYZ<f32>) {
    let ray_end = origin + direction * maximum;
    let (ray_parameter, segment_parameter) =
        closest_segment_parameters(origin, ray_end, start, end);
    let on_ray = origin + (ray_end - origin) * ray_parameter;
    let on_segment = start + (end - start) * segment_parameter;
    (
        ray_parameter * maximum,
        (on_segment - on_ray).length(),
        on_segment,
    )
}

/// 一次原射线的数值适配；公共三角核保持唯一，不在每片三角上重算归一化。
pub(super) struct FaceRay {
    ray: rcmg_geometry::ray_query::Ray3,
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    length: f64,
}
impl FaceRay {
    pub(super) fn new(origin: XYZ<f32>, direction: XYZ<f32>) -> Option<Self> {
        let wide = |p: XYZ<f32>| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z));
        let d = wide(direction);
        let ray = rcmg_geometry::ray_query::Ray3::new(wide(origin), d).ok()?;
        Some(Self {
            ray,
            origin,
            direction,
            length: d.x.hypot(d.y).hypot(d.z),
        })
    }
    pub(super) fn triangle(
        &self,
        triangle: [XYZ<f32>; 3],
        maximum: f32,
    ) -> Option<(f32, XYZ<f32>)> {
        let [a, b, c] = triangle.map(|p| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z)));
        let hit = rcmg_geometry::ray_query::ray_triangle(&self.ray, a, b, c).ok()??;
        let parameter = hit.distance / self.length;
        if !parameter.is_finite() || parameter < 0. || parameter > f64::from(maximum) {
            return None;
        }
        let parameter = parameter as f32;
        Some((parameter, self.origin + self.direction * parameter))
    }
}

pub(super) fn triangle_ray(
    triangle: [XYZ<f32>; 3],
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    maximum: f32,
) -> Option<(f32, XYZ<f32>)> {
    FaceRay::new(origin, direction)?.triangle(triangle, maximum)
}

pub(super) fn triangle_intersects_volume(triangle: [XYZ<f32>; 3], volume: &ConvexVolume) -> bool {
    if triangle
        .iter()
        .any(|point| volume.contains_point(*point, 1.0e-6))
    {
        return true;
    }
    if [[0, 1], [1, 2], [2, 0]]
        .into_iter()
        .any(|edge| volume.intersects_segment(triangle[edge[0]], triangle[edge[1]], 1.0e-6))
    {
        return true;
    }
    const EDGES: [[usize; 2]; 12] = [
        [0, 1],
        [1, 2],
        [2, 3],
        [3, 0],
        [4, 5],
        [5, 6],
        [6, 7],
        [7, 4],
        [0, 4],
        [1, 5],
        [2, 6],
        [3, 7],
    ];
    EDGES.into_iter().any(|edge| {
        let start = volume.corners()[edge[0]];
        let end = volume.corners()[edge[1]];
        let direction = end - start;
        let length = direction.length();
        length > 1.0e-8 && triangle_ray(triangle, start, direction / length, length).is_some()
    })
}

fn closest_segment_parameters(
    first_start: XYZ<f32>,
    first_end: XYZ<f32>,
    second_start: XYZ<f32>,
    second_end: XYZ<f32>,
) -> (f32, f32) {
    let first = first_end - first_start;
    let second = second_end - second_start;
    let offset = first_start - second_start;
    let a = first.dot(first);
    let e = second.dot(second);
    let epsilon = 1.0e-12;
    if a <= epsilon && e <= epsilon {
        return (0.0, 0.0);
    }
    if a <= epsilon {
        return (0.0, (second.dot(offset) / e).clamp(0.0, 1.0));
    }
    let c = first.dot(offset);
    if e <= epsilon {
        return ((-c / a).clamp(0.0, 1.0), 0.0);
    }
    let b = first.dot(second);
    let f = second.dot(offset);
    let denominator = a * e - b * b;
    let mut first_parameter = if denominator.abs() > epsilon {
        ((b * f - c * e) / denominator).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut second_parameter = (b * first_parameter + f) / e;
    if second_parameter < 0.0 {
        second_parameter = 0.0;
        first_parameter = (-c / a).clamp(0.0, 1.0);
    } else if second_parameter > 1.0 {
        second_parameter = 1.0;
        first_parameter = ((b - c) / a).clamp(0.0, 1.0);
    }
    (first_parameter, second_parameter)
}

#[cfg(test)]
#[path = "geometry/scale_tests.rs"]
mod scale_tests;
