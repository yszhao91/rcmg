//! 仅识别原孔顶精确位于原外边开区间；不作近点焊接或重造边界坐标。
use super::super::super::control::{PolygonWorkError, charge};
use super::super::super::{PlanarPolygonVertex, orientation};
use alloc::vec::Vec;

pub(super) fn inside<E>(
    a: [f64; 2],
    b: [f64; 2],
    p: [f64; 2],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<bool, PolygonWorkError<E>> {
    // 原环已核有限与非零边；包围盒只排除，不用距离/epsilon授予T触点资格。
    if p == a || p == b || (0..2).any(|i| p[i] < a[i].min(b[i]) || p[i] > a[i].max(b[i])) {
        return Ok(false);
    }
    charge(work, 1)?;
    Ok(orientation(a, b, p)? == 0)
}

pub(super) fn insert<T: Clone, E>(
    outer: &mut Vec<PlanarPolygonVertex<T>>,
    at: usize,
    point: &PlanarPolygonVertex<T>,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<(), PolygonWorkError<E>> {
    // 仅满容量时另计旧缓冲可能整体搬移；所有移动及payload克隆前计费。
    if outer.len() == outer.capacity() {
        charge(work, outer.len())?;
    }
    // 保原外顶点/短段，仅插入原孔点自身。
    charge(work, outer.len() - at)?;
    charge(work, 1)?;
    outer.insert(at + 1, point.clone());
    Ok(())
}

#[cfg(test)]
#[path = "bridge_touch_edge/tests.rs"]
mod tests;
