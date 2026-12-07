//! 原Geometry线段关系与Spatial候选的组合，不另造求交核。
use super::{index::EdgeIndex, types::*};
use rcmg_geometry::line_incidence::{SegmentIntersection2, intersect_segments_2d};

pub(super) fn run(
    edges: &mut [Edge],
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<(), PolygonError> {
    let mut cut_count = edges
        .len()
        .checked_mul(2)
        .ok_or(PolygonError::BudgetExceeded)?;
    work.capacity(cut_count)?;
    let index = EdgeIndex::new(edges.iter().map(|e| (e.a, e.b)))?;
    for i in 0..edges.len() {
        let e = &edges[i];
        let bounds = [
            [e.a.x.min(e.b.x), e.a.x.max(e.b.x)],
            [e.a.y.min(e.b.y), e.a.y.max(e.b.y)],
        ];
        for j in index.query(bounds, work)?.into_iter().filter(|&j| j > i) {
            work.add(1)?;
            let (left, right) = edges.split_at_mut(j);
            let a = &mut left[i];
            let b = &mut right[0];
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
