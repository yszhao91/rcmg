//! 原孔桥与可见性循环；只在原遍历和复制前借用工作回调。

use alloc::vec::Vec;

#[path = "bridge/candidates.rs"]
mod candidates;
#[path = "bridge_touch.rs"]
mod touch;

use super::boundary::PolygonBoundaryPolicy;
use super::bridge_numeric::BridgeNumericQualification;
use super::control::{PolygonWorkError, charge};
use super::predicates::{bridge_conflicts_with_edge_for, distance2, point_in_polygon};
use super::{PlanarPolygonVertex, PolygonTriangulationError};

pub(super) fn bridge<P: PolygonBoundaryPolicy, T: Clone, E>(
    mut outer: Vec<PlanarPolygonVertex<T>>,
    hole: &[PlanarPolygonVertex<T>],
    pending_holes: &[Vec<PlanarPolygonVertex<T>>],
    tolerance: f64,
    qualification: &BridgeNumericQualification,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<PlanarPolygonVertex<T>>, PolygonWorkError<E>> {
    let _trace = rcmg_core::diagnostics::stage("mesh-hole-bridge-total");
    let contact = {
        let _trace = rcmg_core::diagnostics::stage("mesh-hole-bridge-contact");
        touch::resolve(&mut outer, hole, work)?
    };
    if let Some((outer_index, hole_index)) = contact {
        charge(work, outer.len())?;
        charge(work, hole.len())?;
        let mut merged = Vec::with_capacity(outer.len() + hole.len());
        merged.extend_from_slice(&outer[..=outer_index]);
        for offset in 1..=hole.len() {
            merged.push(hole[(hole_index + offset) % hole.len()].clone());
        }
        merged.extend_from_slice(&outer[outer_index + 1..]);
        return Ok(merged);
    }
    let selection_trace = rcmg_core::diagnostics::stage("mesh-hole-bridge-selection");
    let nearest_first = qualification.permits_distance_pruning();
    charge(work, hole.len())?;
    let hole_index = (0..hole.len())
        .max_by(|left, right| hole[*left].point[0].total_cmp(&hole[*right].point[0]))
        .ok_or(PolygonTriangulationError::DegenerateLoop)?;
    let mut outer_index: Option<usize> = None;
    let mut candidates =
        candidates::Candidates::new(&outer, hole[hole_index].point, nearest_first, work)?;
    while let Some(index) = candidates.next(work)? {
        charge(work, 1)?;
        // 资格域按(原distance2,原occurrence索引)递增；同坐标不同扇区仍独立保留。
        // 首条获原wedge/visible证书的桥即原全扫描最优，后续不能更短或更早同距。
        // 同坐标的孔桥复制点拥有不同局部扇区，不能因几何相同就任取首个occurrence。
        // 外环CCW和孔CW均取有向左侧材料；两端都获证后才进入原可见性/最近点选择。
        if !super::ear_wedge::contains_point(
            outer[(index + outer.len() - 1) % outer.len()].point,
            outer[index].point,
            outer[(index + 1) % outer.len()].point,
            hole[hole_index].point,
            work,
        )? || !super::ear_wedge::contains_point(
            hole[(hole_index + hole.len() - 1) % hole.len()].point,
            hole[hole_index].point,
            hole[(hole_index + 1) % hole.len()].point,
            outer[index].point,
            work,
        )? {
            continue;
        }
        if !visible::<P, _, _>(
            hole[hole_index].point,
            outer[index].point,
            &outer,
            hole,
            pending_holes,
            tolerance,
            work,
        )? {
            continue;
        }
        if nearest_first {
            outer_index = Some(index);
            break;
        }
        // 非资格f64保原扫描次序、比较与工作检查点，不能隐藏原数值错误。
        if outer_index.is_none_or(|best| {
            distance2(hole[hole_index].point, outer[index].point)
                .total_cmp(&distance2(hole[hole_index].point, outer[best].point))
                .is_lt()
        }) {
            outer_index = Some(index);
        }
    }
    let outer_index = outer_index.ok_or(PolygonTriangulationError::InvisibleHoleBridge)?;
    drop(selection_trace);
    // 各项分开计入，避免为工作计数新增尺寸加法；原容量表达式不改。
    charge(work, outer.len())?;
    charge(work, hole.len())?;
    charge(work, 2)?;
    let mut merged = Vec::with_capacity(outer.len() + hole.len() + 2);
    merged.extend_from_slice(&outer[..=outer_index]);
    for offset in 0..hole.len() {
        merged.push(hole[(hole_index + offset) % hole.len()].clone());
    }
    merged.push(hole[hole_index].clone());
    merged.push(outer[outer_index].clone());
    merged.extend_from_slice(&outer[outer_index + 1..]);
    Ok(merged)
}

fn visible<P: PolygonBoundaryPolicy, T, E>(
    a: [f64; 2],
    b: [f64; 2],
    outer: &[PlanarPolygonVertex<T>],
    hole: &[PlanarPolygonVertex<T>],
    pending_holes: &[Vec<PlanarPolygonVertex<T>>],
    tolerance: f64,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<bool, PolygonWorkError<E>> {
    if intersects_ring::<P, _, _>(a, b, outer, tolerance, work)?
        || intersects_ring::<P, _, _>(a, b, hole, tolerance, work)?
    {
        return Ok(false);
    }
    let midpoint = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    charge(work, outer.len())?;
    if !point_in_polygon(midpoint, outer)? {
        return Ok(false);
    }
    charge(work, hole.len())?;
    if point_in_polygon(midpoint, hole)? {
        return Ok(false);
    }
    for pending in pending_holes {
        charge(work, 1)?;
        if intersects_ring::<P, _, _>(a, b, pending, tolerance, work)? {
            return Ok(false);
        }
        charge(work, pending.len())?;
        if point_in_polygon(midpoint, pending)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn intersects_ring<P: PolygonBoundaryPolicy, T, E>(
    a: [f64; 2],
    b: [f64; 2],
    ring: &[PlanarPolygonVertex<T>],
    tolerance: f64,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<bool, PolygonWorkError<E>> {
    for index in 0..ring.len() {
        charge(work, 1)?;
        let c = ring[index].point;
        let d = ring[(index + 1) % ring.len()].point;
        // 共端点不能豁免正长度重叠；四次认证前先向原调用方申请工作。
        charge(work, 4)?;
        if bridge_conflicts_with_edge_for::<P>(a, b, c, d, tolerance)? {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
#[path = "bridge/prune_tests.rs"]
mod prune_tests;

#[cfg(test)]
#[path = "bridge/metric_prune_tests.rs"]
mod metric_prune_tests;

#[cfg(test)]
#[path = "bridge/priority_growth_tests.rs"]
mod priority_growth_tests;

// 测试只关闭资格，不复制桥选择算法；生产资格在原公共规范化入口累计。
#[cfg(test)]
fn bridge_for_test<P: PolygonBoundaryPolicy, T: Clone, E>(
    outer: Vec<PlanarPolygonVertex<T>>,
    hole: &[PlanarPolygonVertex<T>],
    pending: &[Vec<PlanarPolygonVertex<T>>],
    tolerance: f64,
    prune: bool,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<PlanarPolygonVertex<T>>, PolygonWorkError<E>> {
    let mut qualification = BridgeNumericQualification::default();
    for ring in core::iter::once(outer.as_slice())
        .chain(core::iter::once(hole))
        .chain(pending.iter().map(Vec::as_slice))
    {
        qualification.observe_ring(ring.len());
        for vertex in ring {
            qualification.observe_point(vertex.point);
        }
    }
    qualification.include_bridge_copies(pending.len() + 1);
    if !prune {
        qualification.disable_for_test();
    }
    bridge::<P, _, _>(outer, hole, pending, tolerance, &qualification, work)
}
