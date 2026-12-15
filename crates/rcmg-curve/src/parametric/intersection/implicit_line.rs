//! 原隐式直线入口：几何线性证书与共同曲线—平面搜索，无私有Newton。
mod nonlinear;
use super::ParametricCurve;
use crate::{
    CurveIntersectionError as Error, CurveIntersectionReport as Report, UnresolvedCurveRegion,
    UnresolvedReason,
};
use alloc::{vec, vec::Vec};
use rcmg_geometry::line_incidence::{
    LineIncidenceError, LineIncidenceExact, LineParameterDomain, certify_line_incidence_domains_f32,
};

pub(super) fn query(
    curve: &ParametricCurve,
    line: &ParametricCurve,
    domain: LineParameterDomain,
    tolerance: f32,
) -> Result<Report<f32, 1>, Error> {
    if !curve.is_valid() || !line.is_valid() || !tolerance.is_finite() || tolerance <= 0. {
        return Err(Error::InvalidInput);
    }
    let ParametricCurve::Line { start, end } = line else {
        return Err(Error::InvalidInput);
    };
    let points = [[start.x, start.y], [end.x, end.y]];
    if points[0] == points[1] {
        return Err(Error::InvalidInput);
    }
    if let ParametricCurve::Line { start, end } = curve {
        let source = [[start.x, start.y], [end.x, end.y]];
        if source[0] != source[1] {
            return linear(curve, source, points, domain, tolerance);
        }
    }
    if super::analytic::circle(curve).is_some() {
        return super::round_line::query(curve, points, domain, tolerance);
    }
    nonlinear::query(curve, points, domain, tolerance)
}
fn linear(
    curve: &ParametricCurve,
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    domain: LineParameterDomain,
    tolerance: f32,
) -> Result<Report<f32, 1>, Error> {
    let relation =
        certify_line_incidence_domains_f32(first, LineParameterDomain::Segment, second, domain);
    let mut report = Report {
        intersections: Vec::new(),
        unresolved: Vec::new(),
        visited_regions: 1,
    };
    let unknown = |reason| UnresolvedCurveRegion {
        ranges: [curve.domain()],
        reason,
    };
    let mut project = |proof: rcmg_geometry::line_incidence::CertifiedLineIntersection,
                       overlap|
     -> Result<(), Error> {
        match super::line_projection::project(proof, overlap, tolerance, [first, second])? {
            Some(hit) => report.intersections.push(hit),
            None => report
                .unresolved
                .push(unknown(UnresolvedReason::ParameterResolution)),
        }
        Ok(())
    };
    match relation {
        Ok(LineIncidenceExact::Disjoint) => {}
        Ok(LineIncidenceExact::Point(value)) => project(value, false)?,
        Ok(LineIncidenceExact::Overlap(value)) => {
            // 第一侧是有限曲线，真实交集必有两个有限边界；禁止把整段当离散点全覆盖。
            for point in value.into_ends().map_err(|_| Error::NumericalRange)? {
                project(point, true)?;
            }
            report
                .unresolved
                .push(unknown(UnresolvedReason::UncertifiedCoverage));
        }
        Err(LineIncidenceError::InvalidInput) => return Err(Error::InvalidInput),
        Err(LineIncidenceError::Uncertain) => report
            .unresolved
            .push(unknown(UnresolvedReason::UncertifiedCoverage)),
    }
    Ok(report)
}
