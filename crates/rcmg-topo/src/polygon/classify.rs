//! 定位与面积均消费Geometry原数值合同，不重复绕数/方向谓词。
use super::{
    index::EdgeIndex,
    types::{Atom, PolygonError, PolygonFillRule, Work},
};
use rcmg_core::XY;
use rcmg_geometry::{oriented_line_area_interval, winding_edges};
use rcmg_scalar::Interval64;

/// 对同一已分割图查询向右射线；原边来源只贡献方向/次数，不再混用旧坐标。
pub(super) fn material_winding(
    p: XY<f64>,
    nodes: &[XY<f64>],
    atoms: &[Atom],
    index: &EdgeIndex,
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<[i64; 2], PolygonError> {
    if !p.x.is_finite() || !p.y.is_finite() {
        return Err(PolygonError::NumericResolution);
    }
    if p.x > index.upper_x() {
        return Ok([0, 0]);
    }
    let candidates = index.query([[p.x, index.upper_x()], [p.y, p.y]], work)?;
    let mut counts = [0; 2];
    work.add(candidates.iter().try_fold(0usize, |n, &id| {
        n.checked_add(atoms[id].sources.len())
            .ok_or(PolygonError::BudgetExceeded)
    })?)?;
    for (operand, count) in counts.iter_mut().enumerate() {
        work.add(candidates.len())?;
        let result = winding_edges(
            [p.x, p.y],
            candidates.iter().flat_map(|&id| {
                let e = &atoms[id];
                let (a, b) = (nodes[e.from], nodes[e.to]);
                e.sources.iter().filter_map(move |s| {
                    if s.operand as usize != operand {
                        return None;
                    }
                    Some(if s.parameters[1] > s.parameters[0] {
                        ([a.x, a.y], [b.x, b.y])
                    } else {
                        ([b.x, b.y], [a.x, a.y])
                    })
                })
            }),
        )
        .map_err(|_| PolygonError::NumericResolution)?;
        if result.boundary {
            return Err(PolygonError::NumericResolution);
        }
        *count = result.count;
    }
    Ok(counts)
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
