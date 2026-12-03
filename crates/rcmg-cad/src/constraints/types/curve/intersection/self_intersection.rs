//! 一般参数曲线的非相邻参数分支自交检测。

use alloc::vec::Vec;

use super::{
    CurveIntersection, ParametricCurve, refine, sample_count, sampled_parameters, segment_closest,
    segment_intersection, squared_distance,
};

pub(super) fn intersections(curve: &ParametricCurve, tolerance: f32) -> Vec<CurveIntersection> {
    if !requires_search(curve) {
        return Vec::new();
    }
    let sample_count = sample_count(curve).max(16);
    let samples = sampled_parameters(curve, sample_count);
    let segment_count = samples.len().saturating_sub(1);
    let closed = curve_is_closed(curve, tolerance);
    let mut seeds = Vec::new();
    for first in 0..segment_count {
        for second in first + 2..segment_count {
            if closed && first == 0 && second + 1 == segment_count {
                continue;
            }
            let (ta0, a0) = samples[first];
            let (ta1, a1) = samples[first + 1];
            let (tb0, b0) = samples[second];
            let (tb1, b1) = samples[second + 1];
            if let Some((u, v)) = segment_intersection(a0, a1, b0, b1, tolerance) {
                seeds.push((lerp(ta0, ta1, u), lerp(tb0, tb1, v)));
            } else if let Some((u, v, distance)) = segment_closest(a0, a1, b0, b1)
                && distance <= tolerance * 4.0
            {
                seeds.push((lerp(ta0, ta1, u), lerp(tb0, tb1, v)));
            }
        }
    }
    let (domain_start, domain_end) = curve.domain();
    let domain_span = (domain_end - domain_start).abs().max(1.0e-8);
    let minimum_separation = domain_span / sample_count as f32 * 0.5;
    let mut result = Vec::<CurveIntersection>::new();
    for (first, second) in seeds {
        let Some(mut hit) = refine(curve, curve, first, second, tolerance) else {
            continue;
        };
        let separation =
            parameter_separation(hit.parameter_a, hit.parameter_b, domain_span, closed);
        if separation <= minimum_separation {
            continue;
        }
        if hit.parameter_b < hit.parameter_a {
            core::mem::swap(&mut hit.parameter_a, &mut hit.parameter_b);
        }
        let parameter_tolerance = tolerance.max(1.0e-6) / domain_span.max(1.0);
        if result.iter().any(|existing| {
            squared_distance(existing.point, hit.point) <= tolerance * tolerance
                && (existing.parameter_a - hit.parameter_a).abs() <= parameter_tolerance
                && (existing.parameter_b - hit.parameter_b).abs() <= parameter_tolerance
        }) {
            continue;
        }
        result.push(hit);
    }
    result.sort_by(|left, right| {
        left.parameter_a
            .total_cmp(&right.parameter_a)
            .then_with(|| left.parameter_b.total_cmp(&right.parameter_b))
    });
    result
}

fn requires_search(curve: &ParametricCurve) -> bool {
    match curve {
        // 仅原Curve Owner获证单射才免自交搜索；未知不是无交，原Metric正文继续处理。
        ParametricCurve::Bezier { control_points } => {
            rcmg_curve::bezier::monotone_coordinate(control_points).is_none()
        }
        ParametricCurve::RationalQuadratic { .. } | ParametricCurve::BSpline { .. } => true,
        _ => false,
    }
}

fn curve_is_closed(curve: &ParametricCurve, tolerance: f32) -> bool {
    matches!(curve, ParametricCurve::BSpline { closed: true, .. })
        || (curve.point_at(curve.domain().0) - curve.point_at(curve.domain().1)).length()
            <= tolerance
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
