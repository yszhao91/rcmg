//! 原三维共面验证/投影；面方向复用Mesh唯一Newell核，距离容差不与面积量直接比较。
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
    // f64后端不静默窄化调用方原数据；原生f32/f64可无损进入。
    if points.iter().zip(&coordinates).any(|(p, c)| {
        T::from_f64(c[0]) != p.x || T::from_f64(c[1]) != p.y || T::from_f64(c[2]) != p.z
    }) {
        return Err(PolygonTriangulationError::NumericalFailure);
    }
    let unit_normal = crate::polygon_unit_normal(&coordinates).map_err(|e| match e {
        crate::MeshNormalError::NonFiniteInput => PolygonTriangulationError::NonFiniteInput,
        crate::MeshNormalError::NumericRange => PolygonTriangulationError::NumericalFailure,
        crate::MeshNormalError::InsufficientVertices | crate::MeshNormalError::ZeroAreaEstimate => {
            PolygonTriangulationError::DegenerateLoop
        }
    })?;
    let origin = XYZ::new(coordinates[0][0], coordinates[0][1], coordinates[0][2]);
    let direction = XYZ::new(unit_normal[0], unit_normal[1], unit_normal[2]);
    if coordinates
        .iter()
        .any(|p| (XYZ::new(p[0], p[1], p[2]) - origin).dot(direction).abs() > tolerance)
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
