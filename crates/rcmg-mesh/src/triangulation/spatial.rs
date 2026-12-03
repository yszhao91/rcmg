//! 原三维共面验证与二维投影；算法逐字迁移，复用原二维三角化。
use super::{
    PlanarPolygonVertex, PolygonTriangulationError, PolygonTriangulationOptions,
    triangulate_planar_polygon,
};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 对三维简单共面多边形三角化，返回输入顶点索引。
pub fn triangulate_simple_polygon_3d<T: FloatScalar + Into<f64>>(
    points: &[XYZ<T>],
    tolerance: f64,
) -> Result<Vec<[usize; 3]>, PolygonTriangulationError> {
    if points.len() < 3 {
        return Err(PolygonTriangulationError::DegenerateLoop);
    }
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(PolygonTriangulationError::NonFiniteInput);
    }
    let coordinates = points
        .iter()
        .map(|point| [point.x.into(), point.y.into(), point.z.into()])
        .collect::<Vec<_>>();
    if coordinates.iter().flatten().any(|value| !value.is_finite()) {
        return Err(PolygonTriangulationError::NonFiniteInput);
    }
    let normal = newell_normal(&coordinates);
    let normal_length = length3(normal);
    if normal_length <= tolerance {
        return Err(PolygonTriangulationError::DegenerateLoop);
    }
    let unit_normal = normal.map(|value| value / normal_length);
    let origin = coordinates[0];
    if coordinates
        .iter()
        .any(|point| dot3(sub3(*point, origin), unit_normal).abs() > tolerance)
    {
        return Err(PolygonTriangulationError::NonPlanarPolygon);
    }
    let projected = coordinates
        .iter()
        .enumerate()
        .map(|(index, point)| PlanarPolygonVertex {
            point: project(*point, unit_normal),
            payload: index,
        })
        .collect::<Vec<_>>();
    triangulate_planar_polygon(
        &projected,
        &[],
        PolygonTriangulationOptions {
            distance_tolerance: tolerance,
        },
    )
}

fn newell_normal(points: &[[f64; 3]]) -> [f64; 3] {
    let mut n = [0.0; 3];
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    n
}
fn project(point: [f64; 3], normal: [f64; 3]) -> [f64; 2] {
    let absolute = normal.map(f64::abs);
    if absolute[0] >= absolute[1] && absolute[0] >= absolute[2] {
        if normal[0] >= 0.0 {
            [point[1], point[2]]
        } else {
            [point[2], point[1]]
        }
    } else if absolute[1] >= absolute[2] {
        if normal[1] >= 0.0 {
            [point[2], point[0]]
        } else {
            [point[0], point[2]]
        }
    } else if normal[2] >= 0.0 {
        [point[0], point[1]]
    } else {
        [point[1], point[0]]
    }
}
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length3(value: [f64; 3]) -> f64 {
    dot3(value, value).sqrt()
}
