//! 一般参数曲线的非相邻参数分支自交检测。

use alloc::vec::Vec;

use super::{ParametricCurve, sample_count, segment_closest, segment_intersection};

use super::planar_pair::{Planar, samples};
use crate::{
    CurveIntersectionError as Error, CurveIntersectionReport as Report, UnresolvedCurveRegion,
    UnresolvedReason,
};

pub(super) fn intersections(curve: &ParametricCurve, tolerance: f32) -> Result<Report<f32>, Error> {
    if !tolerance.is_finite() || tolerance <= 0. || !curve.is_valid() {
        return Err(Error::InvalidInput);
    }
    let domain = curve.domain();
    let span = domain.1 - domain.0;
    if !span.is_finite() || span <= 0. {
        return Err(Error::NumericalRange);
    }
    let mut report = Report {
        intersections: Vec::new(),
        unresolved: Vec::new(),
        visited_regions: 0,
    };
    let injective = match curve {
        ParametricCurve::Line { start, end } => start.x != end.x || start.y != end.y,
        ParametricCurve::Bezier { control_points } => {
            crate::bezier::monotone_coordinate(control_points).is_some_and(|axis| axis < 2)
        }
        _ => false,
    };
    if injective {
        return Ok(report);
    }
    report.unresolved.push(UnresolvedCurveRegion {
        ranges: [domain; 2],
        reason: UnresolvedReason::SelfIntersectionCoverage,
    });
    if !requires_search(curve) {
        return Ok(report);
    }
    let sample_count = sample_count(curve).max(16);
    let samples = samples(curve)?;
    let segment_count = samples.len().saturating_sub(1);
    let closed = curve_is_closed(curve, tolerance);
    let mut seeds = Vec::new();
    for first in 0..segment_count {
        for second in first + 2..segment_count {
            report.visited_regions += 1;
            if closed && first == 0 && second + 1 == segment_count {
                continue;
            }
            let (ta0, a0) = samples[first];
            let (ta1, a1) = samples[first + 1];
            let (tb0, b0) = samples[second];
            let (tb1, b1) = samples[second + 1];
            if let Some((u, v)) = segment_intersection(a0, a1, b0, b1, tolerance) {
                seeds.push((
                    [lerp(ta0, ta1, u), lerp(tb0, tb1, v)],
                    [(ta0, ta1), (tb0, tb1)],
                ));
            } else if let Some((u, v, distance)) = segment_closest(a0, a1, b0, b1)
                && distance <= tolerance * 4.0
            {
                seeds.push((
                    [lerp(ta0, ta1, u), lerp(tb0, tb1, v)],
                    [(ta0, ta1), (tb0, tb1)],
                ));
            }
        }
    }
    let (domain_start, domain_end) = curve.domain();
    let domain_span = domain_end - domain_start;
    let minimum_separation = domain_span / sample_count as f32 * 0.5;
    let mut result = Vec::<crate::IntersectionPoint<f32>>::new();
    for (seed, ranges) in seeds {
        let Some(mut hit) = crate::intersection::refine_from_seed(
            &Planar(curve),
            &Planar(curve),
            ranges,
            seed,
            tolerance,
            32,
            true,
        )?
        else {
            continue;
        };
        let separation = parameter_separation(hit.t1, hit.t2.unwrap(), domain_span, closed);
        if separation <= minimum_separation {
            continue;
        }
        if hit.t2.unwrap() < hit.t1 {
            let second = hit.t2.replace(hit.t1).unwrap();
            hit.t1 = second;
        }
        let parameter_tolerance = f32::EPSILON * 16.;
        if result.iter().any(|existing| {
            rcmg_core::reduction::norm(
                [
                    existing.point.x - hit.point.x,
                    existing.point.y - hit.point.y,
                ]
                .into_iter(),
            ) <= tolerance
                && ((existing.t1 - hit.t1) / domain_span).abs() <= parameter_tolerance
                && ((existing.t2.unwrap() - hit.t2.unwrap()) / domain_span).abs()
                    <= parameter_tolerance
        }) {
            continue;
        }
        result.push(hit);
    }
    result.sort_by(|left, right| {
        left.t1
            .total_cmp(&right.t1)
            .then_with(|| left.t2.unwrap().total_cmp(&right.t2.unwrap()))
    });
    report.intersections = result;
    Ok(report)
}

fn requires_search(curve: &ParametricCurve) -> bool {
    match curve {
        // 仅原Curve Owner获证单射才免自交搜索；未知不是无交，原Metric正文继续处理。
        ParametricCurve::Bezier { control_points } => {
            !crate::bezier::monotone_coordinate(control_points).is_some_and(|axis| axis < 2)
        }
        ParametricCurve::RationalQuadratic { .. } | ParametricCurve::BSpline { .. } => true,
        _ => false,
    }
}

fn curve_is_closed(curve: &ParametricCurve, tolerance: f32) -> bool {
    matches!(curve, ParametricCurve::BSpline { closed: true, .. }) || {
        let a = curve.point_at(curve.domain().0);
        let b = curve.point_at(curve.domain().1);
        rcmg_core::reduction::norm([a.x - b.x, a.y - b.y].into_iter()) <= tolerance
    }
}

fn parameter_separation(first: f32, second: f32, span: f32, closed: bool) -> f32 {
    let direct = (first - second).abs();
    if closed {
        direct.min((span - direct).abs())
    } else {
        direct
    }
}

fn lerp(first: f32, second: f32, ratio: f32) -> f32 {
    first + (second - first) * ratio
}

#[cfg(test)]
mod tests;
