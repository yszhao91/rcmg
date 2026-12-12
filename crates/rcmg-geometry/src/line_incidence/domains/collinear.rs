//! 共线材料域的有界/半无界/全无界重叠；边界只能来自原输入端点。
use super::*;
fn bounds(line: [[f32; 2]; 2], domain: LineParameterDomain, axis: usize) -> [f64; 2] {
    let [a, b] = line.map(|p| f64::from(p[axis]));
    match domain {
        LineParameterDomain::Segment => [a.min(b), a.max(b)],
        LineParameterDomain::Ray if b > a => [a, f64::INFINITY],
        LineParameterDomain::Ray => [f64::NEG_INFINITY, a],
        LineParameterDomain::Infinite => [f64::NEG_INFINITY, f64::INFINITY],
    }
}
pub(super) fn query(
    first: [[f32; 2]; 2],
    fd: LineParameterDomain,
    second: [[f32; 2]; 2],
    sd: LineParameterDomain,
) -> Result<LineIncidenceExact, LineIncidenceError> {
    let axis = usize::from(first[0][0] == first[1][0]);
    let [a, b] = bounds(first, fd, axis);
    let [c, d] = bounds(second, sd, axis);
    let [lo, hi] = [a.max(c), b.min(d)];
    if lo > hi {
        return Ok(LineIncidenceExact::Disjoint);
    }
    let endpoint =
        |coordinate: f64| -> Result<Option<CertifiedLineIntersection>, LineIncidenceError> {
            if !coordinate.is_finite() {
                return Ok(None);
            }
            let point = first
                .into_iter()
                .chain(second)
                .find(|p| f64::from(p[axis]) == coordinate)
                .ok_or(LineIncidenceError::Uncertain)?;
            let hit = CertifiedLinePoint {
                parameters: [
                    parameter_unbounded(first, point)?,
                    parameter_unbounded(second, point)?,
                ],
                point: point.map(scalar),
            };
            Ok(Some(evidence::from_hit(first, second, hit)?))
        };
    if lo == hi {
        return Ok(LineIncidenceExact::Point(
            endpoint(lo)?.ok_or(LineIncidenceError::Uncertain)?,
        ));
    }
    let mut ends = [endpoint(lo)?, endpoint(hi)?];
    if first[0][axis] > first[1][axis] {
        ends.reverse();
    }
    Ok(LineIncidenceExact::Overlap(
        CertifiedLineOverlap::from_boundaries(ends),
    ))
}
