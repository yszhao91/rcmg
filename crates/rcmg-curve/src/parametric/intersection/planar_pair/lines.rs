//! 同一次Geometry证据的曲线投影；不复制线相交/共线/参数舍入算法。
use super::super::line_projection::project;
use super::*;
use rcmg_geometry::line_incidence::{
    LineIncidenceError, LineIncidenceExact, certify_line_incidence_exact_f32,
};

pub(super) fn query(
    a: &ParametricCurve,
    b: &ParametricCurve,
    tolerance: f32,
) -> Result<Option<Report<f32>>, Error> {
    let (
        ParametricCurve::Line { start: aa, end: ab },
        ParametricCurve::Line { start: ba, end: bb },
    ) = (a, b)
    else {
        return Ok(None);
    };
    let first = [[aa.x, aa.y], [ab.x, ab.y]];
    let second = [[ba.x, ba.y], [bb.x, bb.y]];
    // 常量XY轨迹不是非法原曲线；留给候选入口，不能把退化认证错误伪装为空关系。
    if first[0] == first[1] || second[0] == second[1] {
        return Ok(None);
    }
    let ranges = [a.domain(), b.domain()];
    let mut report = Report {
        intersections: Vec::new(),
        unresolved: Vec::new(),
        visited_regions: 1,
    };
    match certify_line_incidence_exact_f32(first, second) {
        Ok(LineIncidenceExact::Disjoint) => {}
        Ok(LineIncidenceExact::Point(proof)) => {
            if let Some(hit) = project(proof, false, tolerance, [first, second])? {
                report.intersections.push(hit);
            } else {
                report.unresolved.push(UnresolvedCurveRegion {
                    ranges,
                    reason: UnresolvedReason::ParameterResolution,
                });
            }
        }
        Ok(LineIncidenceExact::Overlap(proof)) => {
            for end in proof.into_ends().map_err(|_| Error::NumericalRange)? {
                if let Some(hit) = project(end, true, tolerance, [first, second])? {
                    report.intersections.push(hit)
                }
            }
            // 两个Overlap边界点不是连续重叠区间的完整空间覆盖。
            report.unresolved.push(UnresolvedCurveRegion {
                ranges,
                reason: UnresolvedReason::UncertifiedCoverage,
            });
        }
        Err(LineIncidenceError::InvalidInput) => return Err(Error::InvalidInput),
        Err(LineIncidenceError::Uncertain) => report.unresolved.push(UnresolvedCurveRegion {
            ranges,
            reason: UnresolvedReason::UncertifiedCoverage,
        }),
    }
    Ok(Some(report))
}
