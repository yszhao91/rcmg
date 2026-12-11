//! 三维共面验证/投影；带孔和简单环共用原二维材料域内核。
use super::control::charge;
use super::{
    PlanarPolygonVertex, PolygonTriangulationError as Error, PolygonTriangulationOptions,
    PolygonWorkError, triangulate_planar_polygon_with_work,
};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 对三维简单共面多边形三角化，返回输入顶点下标；保留原便捷入口。
pub fn triangulate_simple_polygon_3d<T: FloatScalar + Into<f64>>(
    points: &[XYZ<T>],
    tolerance: f64,
) -> Result<Vec<[usize; 3]>, Error> {
    match triangulate_polygon_3d_with_work(points, &[], tolerance, &mut |_| {
        Ok::<_, core::convert::Infallible>(())
    }) {
        Ok(t) => Ok(t),
        Err(PolygonWorkError::Geometry(e)) => Err(e),
        Err(PolygonWorkError::Stopped(e)) => match e {},
    }
}
/// 三维共面外环/孔环投影到同一二维 Owner；输入长度和 tolerance 均为 L（Xor 为 m）。
/// 输出下标属于“外环、各孔顺序展开”的原点序列，不焊接或修改坐标。
/// 回调先为高层访问/投影项计费，再沿原二维正文计费；原误差与停止分别保留。
pub fn triangulate_polygon_3d_with_work<T: FloatScalar + Into<f64>, E>(
    outer: &[XYZ<T>],
    holes: &[Vec<XYZ<T>>],
    tolerance: f64,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<[usize; 3]>, PolygonWorkError<E>> {
    charge(work, 1)?;
    if outer.len() < 3 {
        return Err(Error::DegenerateLoop.into());
    }
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(Error::NonFiniteInput.into());
    }
    let count = holes
        .iter()
        .try_fold(outer.len(), |n, h| n.checked_add(h.len()))
        .ok_or(Error::NumericalFailure)?;
    charge(work, count)?;
    let points = outer.iter().chain(holes.iter().flatten());
    let mut coordinates = Vec::with_capacity(count);
    for p in points {
        let c = [p.x.into(), p.y.into(), p.z.into()];
        if c.iter().any(|v| !v.is_finite()) {
            return Err(Error::NonFiniteInput.into());
        }
        if T::from_f64(c[0]) != p.x || T::from_f64(c[1]) != p.y || T::from_f64(c[2]) != p.z {
            return Err(Error::NumericalFailure.into());
        }
        coordinates.push(c);
    }
    charge(work, outer.len())?;
    let normal = crate::polygon_unit_normal(&coordinates[..outer.len()]).map_err(|e| match e {
        crate::MeshNormalError::NonFiniteInput => Error::NonFiniteInput,
        crate::MeshNormalError::NumericRange => Error::NumericalFailure,
        _ => Error::DegenerateLoop,
    })?;
    let origin = XYZ::new(coordinates[0][0], coordinates[0][1], coordinates[0][2]);
    let direction = XYZ::new(normal[0], normal[1], normal[2]);
    charge(work, count)?;
    let mut projected = Vec::with_capacity(count);
    for (id, c) in coordinates.into_iter().enumerate() {
        let p = XYZ::new(c[0], c[1], c[2]) - origin;
        if !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite() || !p.dot(direction).is_finite()
        {
            return Err(Error::NumericalFailure.into());
        }
        if p.dot(direction).abs() > tolerance {
            return Err(Error::NonPlanarPolygon.into());
        }
        projected.push(PlanarPolygonVertex {
            point: project([p.x, p.y, p.z], normal),
            payload: id,
        });
    }
    let mut offset = outer.len();
    let mut inner = Vec::with_capacity(holes.len());
    for h in holes {
        charge(work, h.len())?;
        inner.push(projected[offset..offset + h.len()].to_vec());
        offset += h.len();
    }
    triangulate_planar_polygon_with_work(
        &projected[..outer.len()],
        &inner,
        PolygonTriangulationOptions {
            distance_tolerance: tolerance,
        },
        work,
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
