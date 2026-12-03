//! 精确共同点处按原材料扇区拼接孔；仅唯一真实触点/唯一局部occurrence获准。
use super::super::control::{PolygonWorkError, charge};
use super::super::ear_wedge::contains_point;
use super::super::predicates::bridge_conflicts_with_edge;
use super::super::{PlanarPolygonVertex, PolygonTriangulationError};

#[path = "bridge_touch_edge.rs"]
mod edge;

// find兼容入口保原无Clone payload及仅精确共同顶点合同。
pub(super) fn find<T, E>(
    outer: &[PlanarPolygonVertex<T>],
    hole: &[PlanarPolygonVertex<T>],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Option<(usize, usize)>, PolygonWorkError<E>> {
    Ok(scan(outer, hole, false, work)?.map(|(at, h, _)| (at, h)))
}

// 常态只复用原一轮受控扫描；只有确有T触点才插入并走原唯一扇区/全边证书。
pub(super) fn resolve<T: Clone, E>(
    outer: &mut alloc::vec::Vec<PlanarPolygonVertex<T>>,
    hole: &[PlanarPolygonVertex<T>],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Option<(usize, usize)>, PolygonWorkError<E>> {
    let Some((at, h, is_edge)) = scan(outer, hole, true, work)? else {
        return Ok(None);
    };
    if !is_edge {
        return Ok(Some((at, h)));
    }
    edge::insert(outer, at, &hole[h], work)?;
    find(outer, hole, work)
}

fn scan<T, E>(
    outer: &[PlanarPolygonVertex<T>],
    hole: &[PlanarPolygonVertex<T>],
    include_edge: bool,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Option<(usize, usize, bool)>, PolygonWorkError<E>> {
    let mut shared = None;
    let mut candidate = None;
    let mut edge_contact = None;
    for at in 0..outer.len() {
        for h in 0..hole.len() {
            charge(work, 1)?;
            let p = outer[at].point;
            if p != hole[h].point {
                if include_edge
                    && edge::inside(p, outer[(at + 1) % outer.len()].point, hole[h].point, work)?
                    && edge_contact.replace((at, h)).is_some()
                {
                    return Err(PolygonTriangulationError::InvalidPolygon.into());
                }
                continue;
            }
            if shared.is_some_and(|previous| previous != p) {
                return Err(PolygonTriangulationError::InvalidPolygon.into());
            }
            shared = Some(p);
            let op = outer[(at + outer.len() - 1) % outer.len()].point;
            let on = outer[(at + 1) % outer.len()].point;
            let hp = hole[(h + hole.len() - 1) % hole.len()].point;
            let hn = hole[(h + 1) % hole.len()].point;
            if !contains_point(op, p, on, hp, work)?
                || !contains_point(op, p, on, hn, work)?
                || contains_point(hn, p, hp, op, work)?
                || contains_point(hn, p, hp, on, work)?
            {
                continue;
            }
            if candidate.replace((at, h)).is_some() {
                return Err(PolygonTriangulationError::InvalidPolygon.into());
            }
        }
    }
    if let Some((at, h)) = edge_contact {
        if shared.is_some() {
            return Err(PolygonTriangulationError::InvalidPolygon.into());
        }
        return Ok(Some((at, h, true)));
    }
    if shared.is_none() {
        return Ok(None);
    }
    let (at, h) = candidate.ok_or(PolygonTriangulationError::InvalidPolygon)?;
    // 唯一扇区确定后只做一轮全边关系证书；有触点但不可证时不得退回正长度桥。
    for i in 0..outer.len() {
        for j in 0..hole.len() {
            charge(work, 4)?;
            if bridge_conflicts_with_edge(
                outer[i].point,
                outer[(i + 1) % outer.len()].point,
                hole[j].point,
                hole[(j + 1) % hole.len()].point,
                0.0,
            )? {
                return Err(PolygonTriangulationError::InvalidPolygon.into());
            }
        }
    }
    Ok(Some((at, h, false)))
}

#[cfg(test)]
#[path = "bridge_touch_tests.rs"]
mod tests;
