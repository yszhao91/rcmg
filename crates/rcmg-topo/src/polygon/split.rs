//! 原Geometry线段关系与Spatial候选的组合，不另造求交核。
use super::{index::EdgeIndex, types::*};
use rcmg_geometry::line_incidence::{SegmentIntersection2, intersect_segments_2d};
use rcmg_geometry::{Point2, Segment2};

pub(super) fn run(
    edges: &mut [Edge],
    index: &EdgeIndex,
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<(), PolygonError> {
    let mut cut_count = edges
        .len()
        .checked_mul(2)
        .ok_or(PolygonError::BudgetExceeded)?;
    work.capacity(cut_count)?;
    let tolerance = work.options.tolerance_m;
    for i in 0..edges.len() {
        let e = &edges[i];
        let bounds = [
            [e.a.x.min(e.b.x) - tolerance, e.a.x.max(e.b.x) + tolerance],
            [e.a.y.min(e.b.y) - tolerance, e.a.y.max(e.b.y) + tolerance],
        ];
        for j in index.query(bounds, work)?.into_iter().filter(|&j| j > i) {
            work.add(1)?;
            let (left, right) = edges.split_at_mut(j);
            let a = &mut left[i];
            let b = &mut right[0];
            // 同一显式焊接容差也作用于端点落边；仅焊顶点而漏掉T节点会留下
            // 比舍入误差还薄的重叠边带，后续绕数不再对应实际分割图。
            add_near_endpoints(a, b, &mut cut_count, work)?;
            add_near_endpoints(b, a, &mut cut_count, work)?;
            if a.a.x.min(a.b.x) > b.a.x.max(b.b.x)
                || b.a.x.min(b.b.x) > a.a.x.max(a.b.x)
                || a.a.y.min(a.b.y) > b.a.y.max(b.b.y)
                || b.a.y.min(b.b.y) > a.a.y.max(a.b.y)
            {
                continue;
            }
            match intersect_segments_2d([a.a, a.b], [b.a, b.b])
                .map_err(|_| PolygonError::NumericResolution)?
            {
                SegmentIntersection2::Disjoint => {}
                SegmentIntersection2::Point {
                    point,
                    parameters: [t, u],
                } => {
                    a.cuts.push((t, point));
                    b.cuts.push((u, point));
                    cut_count = cut_count
                        .checked_add(2)
                        .ok_or(PolygonError::BudgetExceeded)?;
                }
                SegmentIntersection2::Overlap {
                    points,
                    first,
                    second,
                } => {
                    for k in 0..2 {
                        let p = points[k];
                        a.cuts.push((first[k], p));
                        b.cuts.push((second[k], p));
                        cut_count = cut_count
                            .checked_add(2)
                            .ok_or(PolygonError::BudgetExceeded)?;
                    }
                }
            }
            work.capacity(cut_count)?;
        }
    }
    Ok(())
}

fn add_near_endpoints(
    source: &Edge,
    target: &mut Edge,
    count: &mut usize,
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<(), PolygonError> {
    let segment = Segment2::new(
        Point2::new(target.a.x, target.a.y),
        Point2::new(target.b.x, target.b.y),
    );
    for p in [source.a, source.b] {
        work.add(1)?;
        if p == target.a || p == target.b {
            continue;
        }
        let tolerance = work.options.tolerance_m;
        if p.x < target.a.x.min(target.b.x) - tolerance
            || p.x > target.a.x.max(target.b.x) + tolerance
            || p.y < target.a.y.min(target.b.y) - tolerance
            || p.y > target.a.y.max(target.b.y) + tolerance
        {
            continue;
        }
        let point = Point2::new(p.x, p.y);
        let closest = segment.closest_point(&point);
        let distance = rcmg_scalar::Root::hypot(p.x - closest.x(), p.y - closest.y());
        if !distance.is_finite() {
            return Err(PolygonError::NumericResolution);
        }
        if distance > work.options.tolerance_m {
            continue;
        }
        let delta = target.b - target.a;
        let t = if delta.x.abs() >= delta.y.abs() {
            (closest.x() - target.a.x) / delta.x
        } else {
            (closest.y() - target.a.y) / delta.y
        };
        if !t.is_finite() {
            return Err(PolygonError::NumericResolution);
        }
        if t > 0. && t < 1. {
            target.cuts.push((t, p));
            *count = count.checked_add(1).ok_or(PolygonError::BudgetExceeded)?;
            work.capacity(*count)?;
        }
    }
    Ok(())
}
