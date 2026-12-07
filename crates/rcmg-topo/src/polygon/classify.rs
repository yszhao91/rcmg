//! 定位与面积均消费Geometry原数值合同，不重复绕数/方向谓词。
use super::types::{PolygonError, PolygonFillRule, Work};
use alloc::vec::Vec;
use rcmg_core::XY;
use rcmg_geometry::{Polygon2, oriented_line_area_interval, winding_edges};
use rcmg_scalar::Interval64;
use rcmg_spatial::IntervalTree;

pub(super) struct MaterialIndex<'a> {
    rings: &'a [Polygon2<f64>],
    edges: Vec<(usize, usize)>,
    horizontal: IntervalTree<usize>,
}
impl<'a> MaterialIndex<'a> {
    pub fn new(rings: &'a [Polygon2<f64>]) -> Result<Self, PolygonError> {
        let edges: Vec<_> = rings
            .iter()
            .enumerate()
            .flat_map(|(r, ring)| (0..ring.vertices.len()).map(move |e| (r, e)))
            .collect();
        let horizontal = IntervalTree::build(edges.iter().enumerate().map(|(id, &(r, e))| {
            let vertices = &rings[r].vertices;
            let a = vertices[e].y;
            let b = vertices[(e + 1) % vertices.len()].y;
            (
                id,
                Interval64::new(a.min(b), a.max(b)).expect("已核有限坐标"),
            )
        }))
        .map_err(|_| PolygonError::NumericResolution)?;
        Ok(Self {
            rings,
            edges,
            horizontal,
        })
    }
    pub fn winding(
        &self,
        p: XY<f64>,
        work: &mut Work<impl FnMut(usize) -> bool>,
    ) -> Result<i64, PolygonError> {
        let candidates = self.horizontal.query_interval_with(
            Interval64::point(p.y).map_err(|_| PolygonError::NumericResolution)?,
            |n| work.add(n),
        )?;
        work.add(candidates.len())?;
        let result = winding_edges(
            [p.x, p.y],
            candidates.into_iter().map(|&id| {
                let (r, e) = self.edges[id];
                let vertices = &self.rings[r].vertices;
                let a = vertices[e];
                let b = vertices[(e + 1) % vertices.len()];
                ([a.x, a.y], [b.x, b.y])
            }),
        )
        .map_err(|_| PolygonError::NumericResolution)?;
        if result.boundary {
            return Err(PolygonError::NumericResolution);
        }
        Ok(result.count)
    }
}
pub(super) fn filled(count: i64, rule: PolygonFillRule) -> bool {
    match rule {
        PolygonFillRule::EvenOdd => count % 2 != 0,
        PolygonFillRule::NonZero => count != 0,
        PolygonFillRule::Positive => count > 0,
        PolygonFillRule::Negative => count < 0,
    }
}
pub(super) fn area(vertices: &[XY<f64>]) -> Result<f64, PolygonError> {
    if vertices
        .iter()
        .any(|v| !v.x.is_finite() || !v.y.is_finite())
    {
        return Err(PolygonError::InvalidInput);
    }
    let point = |p: XY<f64>| {
        [
            Interval64::point(p.x).expect("已验证有限"),
            Interval64::point(p.y).expect("已验证有限"),
        ]
    };
    let value = oriented_line_area_interval(
        vertices
            .iter()
            .zip(vertices.iter().cycle().skip(1))
            .map(|(&a, &b)| (point(a), point(b))),
    )
    .map_err(|_| PolygonError::NumericResolution)?;
    let middle = value.lower() * 0.5 + value.upper() * 0.5;
    if !middle.is_finite() || (value.lower() <= 0. && value.upper() >= 0. && middle != 0.) {
        return Err(PolygonError::NumericResolution);
    }
    Ok(middle)
}
