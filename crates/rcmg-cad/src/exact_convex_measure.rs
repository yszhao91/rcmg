//! 凸平面实体的体积与边界最近点测量。

use rcmg_core::XYZ;

use crate::exact_convex::ExactConvexSolid;

/// 两个凸实体边界上的最近点对。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactConvexClosestPoints {
    /// 第一个实体上的最近点。
    pub first: XYZ<f32>,
    /// 第二个实体上的最近点。
    pub second: XYZ<f32>,
    /// 两点之间的欧氏距离。
    pub distance: f32,
}

/// 使用有向边界三角扇计算闭合凸实体体积。
pub fn convex_solid_volume(solid: &ExactConvexSolid) -> f32 {
    let mut signed_volume = 0.0;
    for face in &solid.faces {
        let vertices = &face.boundary.vertices;
        for index in 1..vertices.len().saturating_sub(1) {
            signed_volume += vertices[0].dot(vertices[index].cross(vertices[index + 1])) / 6.0;
        }
    }
    signed_volume.abs()
}

/// 计算两个凸实体边界的全局最近点。
///
/// 调用者应先执行实体求交；实体发生包含或穿透时，本函数返回的是边界间距，
/// 而不是实体集合之间恒为零的距离。
pub fn closest_points_between_convex_solids(
    first: &ExactConvexSolid,
    second: &ExactConvexSolid,
) -> ExactConvexClosestPoints {
    let mut result = Candidate::default();
    for point in vertices(first) {
        for face in &second.faces {
            for triangle in triangles(&face.boundary.vertices) {
                result.update(point, closest_point_on_triangle(point, triangle));
            }
        }
    }
    for point in vertices(second) {
        for face in &first.faces {
            for triangle in triangles(&face.boundary.vertices) {
                result.update(closest_point_on_triangle(point, triangle), point);
            }
        }
    }
    for first_edge in edges(first) {
        for second_edge in edges(second) {
            let (first_point, second_point) = closest_points_on_segments(first_edge, second_edge);
            result.update(first_point, second_point);
        }
    }
    result.finish()
}

#[derive(Debug, Clone, Copy)]
struct Candidate {
    first: XYZ<f32>,
    second: XYZ<f32>,
    distance_squared: f32,
}

impl Default for Candidate {
    fn default() -> Self {
        Self {
            first: XYZ::new(0.0, 0.0, 0.0),
            second: XYZ::new(0.0, 0.0, 0.0),
            distance_squared: f32::INFINITY,
        }
    }
}

impl Candidate {
    fn update(&mut self, first: XYZ<f32>, second: XYZ<f32>) {
        let distance_squared = (first - second).dot(first - second);
        if distance_squared < self.distance_squared {
            *self = Self {
                first,
                second,
                distance_squared,
            };
        }
    }

    fn finish(self) -> ExactConvexClosestPoints {
        ExactConvexClosestPoints {
            first: self.first,
            second: self.second,
            distance: self.distance_squared.max(0.0).sqrt(),
        }
    }
}

fn vertices(solid: &ExactConvexSolid) -> impl Iterator<Item = XYZ<f32>> + '_ {
    solid
        .faces
        .iter()
        .flat_map(|face| face.boundary.vertices.iter().copied())
}

fn triangles(vertices: &[XYZ<f32>]) -> impl Iterator<Item = [XYZ<f32>; 3]> + '_ {
    (1..vertices.len().saturating_sub(1))
        .map(|index| [vertices[0], vertices[index], vertices[index + 1]])
}

fn edges(solid: &ExactConvexSolid) -> Vec<[XYZ<f32>; 2]> {
    solid
        .faces
        .iter()
        .flat_map(|face| {
            let vertices = &face.boundary.vertices;
            (0..vertices.len())
                .map(move |index| [vertices[index], vertices[(index + 1) % vertices.len()]])
        })
        .collect()
}

fn closest_point_on_triangle(point: XYZ<f32>, triangle: [XYZ<f32>; 3]) -> XYZ<f32> {
    let [a, b, c] = triangle;
    let ab = b - a;
    let ac = c - a;
    let ap = point - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = point - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = point - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denominator = 1.0 / (va + vb + vc);
    a + ab * (vb * denominator) + ac * (vc * denominator)
}

fn closest_points_on_segments(first: [XYZ<f32>; 2], second: [XYZ<f32>; 2]) -> (XYZ<f32>, XYZ<f32>) {
    const EPSILON: f32 = 1.0e-12;
    let d1 = first[1] - first[0];
    let d2 = second[1] - second[0];
    let r = first[0] - second[0];
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);
    let (mut s, mut t);
    if a <= EPSILON && e <= EPSILON {
        return (first[0], second[0]);
    }
    if a <= EPSILON {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);
        if e <= EPSILON {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denominator = a * e - b * b;
            s = if denominator.abs() > EPSILON {
                ((b * f - c * e) / denominator).clamp(0.0, 1.0)
            } else {
                0.0
            };
            t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
        }
    }
    (first[0] + d1 * s, second[0] + d2 * t)
}
