//! 按边两侧实际材料选择净边界；索引缩小采样与邻边距离候选。
use super::{arc, classify, index::EdgeIndex, types::*};
use crate::BooleanOp;
use alloc::vec::Vec;
use rcmg_core::XY;
use rcmg_geometry::{Point2, Segment2};

fn distance(p: XY<f64>, a: XY<f64>, b: XY<f64>) -> f64 {
    Segment2::new(Point2::new(a.x, a.y), Point2::new(b.x, b.y))
        .distance_to_point(&Point2::new(p.x, p.y))
}
pub(super) fn select(
    nodes: &[XY<f64>],
    atoms: Vec<Atom>,
    edges: &[Edge],
    index: &EdgeIndex,
    op: BooleanOp,
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<Vec<Atom>, PolygonError> {
    let mut output = Vec::new();
    let counts = arc::classify(nodes.len(), &atoms, work, |id, work| {
        let atom = &atoms[id];
        let (p, q) = (nodes[atom.from], nodes[atom.to]);
        let d = q - p;
        let length = rcmg_scalar::Root::hypot(d.x, d.y);
        let mid = p + d * 0.5;
        let mut clearance = length * 0.125;
        let bounds = [
            [mid.x - clearance, mid.x + clearance],
            [mid.y - clearance, mid.y + clearance],
        ];
        for other_id in index.query(bounds, work)? {
            work.add(1)?;
            let other = &edges[other_id];
            work.add(atom.sources.len())?;
            if atom.sources.iter().any(|source| {
                (source.operand, source.contour, source.edge)
                    == (
                        other.source.operand,
                        other.source.contour,
                        other.source.edge,
                    )
            }) {
                continue;
            }
            clearance = clearance.min(distance(mid, other.a, other.b) * 0.25);
        }
        if !clearance.is_finite() || clearance <= 0. {
            return Err(PolygonError::NumericResolution);
        }
        let n = XY::new(-d.y / length, d.x / length) * clearance;
        let right_count = classify::material_winding(mid - n, edges, index, work)?;
        // 沿原有向边从右跨到左，绕数增加1；重合边累加各自来源，不能只按布尔值猜内外。
        let mut left_count = right_count;
        for (count, change) in left_count.iter_mut().zip(arc::increment(atom, work)?) {
            *count = count
                .checked_add(change)
                .ok_or(PolygonError::BudgetExceeded)?;
        }
        // 独立实际左侧定位核对传播，不以NonZero下“都为真”掩盖错误分割/次数差异。
        let actual_left = classify::material_winding(mid + n, edges, index, work)?;
        if left_count != actual_left {
            return Err(PolygonError::NumericResolution);
        }
        Ok([left_count, right_count])
    })?;
    for (atom, [left_count, right_count]) in atoms.iter().zip(counts) {
        work.add(1)?;
        let material = |counts: [i64; 2]| {
            let aa = classify::filled(counts[0], work.options.subject_fill);
            let bb = classify::filled(counts[1], work.options.clip_fill);
            match op {
                BooleanOp::Union => aa || bb,
                BooleanOp::Intersection => aa && bb,
                BooleanOp::Difference => aa && !bb,
                BooleanOp::SymmetricDifference => aa != bb,
            }
        };
        let (left, right) = (material(left_count), material(right_count));
        if left == right {
            continue;
        }
        let mut selected = Atom {
            from: atom.from,
            to: atom.to,
            sources: atom.sources.clone(),
        };
        if !left {
            core::mem::swap(&mut selected.from, &mut selected.to);
            for source in &mut selected.sources {
                source.parameters.reverse();
            }
        }
        output.push(selected);
    }
    Ok(output)
}
