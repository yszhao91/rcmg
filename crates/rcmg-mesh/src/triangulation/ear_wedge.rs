//! 对角线必须位于该真实轮廓occurrence的局部材料楔，不借同坐标替换邻接。
use super::control::{PolygonWorkError, charge};
use super::{PlanarPolygonVertex, orientation};

pub(super) fn contains<T, E>(
    vertices: &[PlanarPolygonVertex<T>],
    polygon: &[usize],
    at: usize,
    to: usize,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<bool, PolygonWorkError<E>> {
    let previous = vertices[polygon[(at + polygon.len() - 1) % polygon.len()]].point;
    let point = vertices[polygon[at]].point;
    let next = vertices[polygon[(at + 1) % polygon.len()]].point;
    let target = vertices[polygon[to]].point;
    contains_point(previous, point, next, target, work)
}

pub(super) fn contains_point<E>(
    previous: [f64; 2],
    point: [f64; 2],
    next: [f64; 2],
    target: [f64; 2],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<bool, PolygonWorkError<E>> {
    charge(work, 3)?;
    let turn = orientation(previous, point, next)?;
    if turn >= 0 {
        Ok(orientation(point, target, next)? <= 0 && orientation(point, previous, target)? <= 0)
    } else {
        Ok(orientation(point, target, previous)? > 0 || orientation(point, next, target)? > 0)
    }
}
