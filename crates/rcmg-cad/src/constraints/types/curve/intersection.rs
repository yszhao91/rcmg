//! 二维参数曲线交点候选与双参数 Newton 精化。

extern crate alloc;

mod analytic;
mod refinement;
mod self_intersection;
use refinement::refine;

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::ParametricCurve;

/// 两条曲线在草图平面内的交点及双方参数。
#[derive(Debug, Clone, Copy)]
pub struct CurveIntersection {
    pub point: XYZ<f32>,
    pub parameter_a: f32,
    pub parameter_b: f32,
    pub tangent: bool,
}

/// 直线参数 `origin + direction * t` 的有效域。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineParameterDomain {
    Segment,
    Ray,
    Infinite,
}

impl ParametricCurve {
    /// 计算二维草图曲线交点，并用解析导数精化参数。
    pub fn intersections_with(&self, other: &Self, tolerance: f32) -> Vec<CurveIntersection> {
        let tolerance = tolerance.max(1.0e-6);
        if let Some(intersections) = analytic::intersections(self, other, tolerance) {
            return intersections;
        }
        let samples_a = sampled_parameters(self, sample_count(self));
        let samples_b = sampled_parameters(other, sample_count(other));
        let mut seeds = Vec::new();
        for window_a in samples_a.windows(2) {
            let (ta0, a0) = window_a[0];
            let (ta1, a1) = window_a[1];
            for window_b in samples_b.windows(2) {
                let (tb0, b0) = window_b[0];
                let (tb1, b1) = window_b[1];
                if let Some((u, v)) = segment_intersection(a0, a1, b0, b1, tolerance) {
                    seeds.push((lerp(ta0, ta1, u), lerp(tb0, tb1, v)));
                } else if let Some((u, v, distance)) = segment_closest(a0, a1, b0, b1)
                    && distance <= tolerance * 4.0
                {
                    seeds.push((lerp(ta0, ta1, u), lerp(tb0, tb1, v)));
                }
            }
        }
        let mut result: Vec<CurveIntersection> = Vec::new();
        for (parameter_a, parameter_b) in seeds {
            let Some(intersection) = refine(self, other, parameter_a, parameter_b, tolerance)
            else {
                continue;
            };
            if result.iter().any(|existing| {
                squared_distance(existing.point, intersection.point) <= tolerance * tolerance
            }) {
                continue;
            }
            result.push(intersection);
        }
        result.sort_by(|left, right| left.parameter_a.total_cmp(&right.parameter_a));
        result
    }

    /// 检测同一参数曲线中相互分离的参数分支交点。
    pub fn self_intersections(&self, tolerance: f32) -> Vec<CurveIntersection> {
        self_intersection::intersections(self, tolerance.max(1.0e-6))
    }

    /// 计算参数曲线与有限线段、射线或无限直线的交点。
    pub fn intersections_with_line(
        &self,
        origin: XYZ<f32>,
        direction: XYZ<f32>,
        domain: LineParameterDomain,
        tolerance: f32,
    ) -> Vec<CurveIntersection> {
        let tolerance = tolerance.max(1.0e-6);
        let direction_length2 = direction.dot(direction);
        if direction_length2 <= 1.0e-12 {
            return Vec::new();
        }
        let samples = sampled_parameters(self, sample_count(self));
        let mut seeds = Vec::new();
        for index in 0..samples.len() {
            let value = line_residual(samples[index].1, origin, direction);
            if value.abs() <= tolerance * direction_length2.sqrt() {
                seeds.push(samples[index].0);
            }
            if index + 1 < samples.len() {
                let next = line_residual(samples[index + 1].1, origin, direction);
                if value.signum() != next.signum() {
                    let ratio = value.abs() / (value.abs() + next.abs()).max(1.0e-12);
                    seeds.push(lerp(samples[index].0, samples[index + 1].0, ratio));
                }
            }
            if index > 0 && index + 1 < samples.len() {
                let previous = line_residual(samples[index - 1].1, origin, direction).abs();
                let next = line_residual(samples[index + 1].1, origin, direction).abs();
                if value.abs() < previous && value.abs() < next {
                    seeds.push(samples[index].0);
                }
            }
        }
        let mut result: Vec<CurveIntersection> = Vec::new();
        for mut parameter in seeds {
            for _ in 0..16 {
                let jet = self.jet(parameter);
                let residual = line_residual(jet.point, origin, direction);
                let derivative = cross2(jet.first, direction);
                if residual.abs() <= tolerance * direction_length2.sqrt()
                    || derivative.abs() <= 1.0e-10
                {
                    break;
                }
                parameter = clamp_domain(self, parameter - residual / derivative);
            }
            let jet = self.jet(parameter);
            if line_residual(jet.point, origin, direction).abs()
                > tolerance * direction_length2.sqrt() * 2.0
            {
                continue;
            }
            let line_parameter = (jet.point - origin).dot(direction) / direction_length2;
            if !line_parameter_valid(domain, line_parameter) {
                continue;
            }
            let candidate = CurveIntersection {
                point: jet.point,
                parameter_a: parameter,
                parameter_b: line_parameter,
                tangent: cross2(jet.first, direction).abs()
                    <= jet.first.length() * direction_length2.sqrt() * 1.0e-4,
            };
            if !result.iter().any(|existing| {
                squared_distance(existing.point, candidate.point) <= tolerance * tolerance
            }) {
                result.push(candidate);
            }
        }
        result.sort_by(|left, right| left.parameter_a.total_cmp(&right.parameter_a));
        result
    }
}

fn sampled_parameters(curve: &ParametricCurve, count: usize) -> Vec<(f32, XYZ<f32>)> {
    let (start, end) = curve.domain();
    (0..=count)
        .map(|index| {
            let parameter = lerp(start, end, index as f32 / count as f32);
            (parameter, curve.point_at(parameter))
        })
        .collect()
}

fn sample_count(curve: &ParametricCurve) -> usize {
    match curve {
        ParametricCurve::Line { .. } => 1,
        ParametricCurve::Circle { .. }
        | ParametricCurve::CircularArc { .. }
        | ParametricCurve::Ellipse { .. }
        | ParametricCurve::EllipticArc { .. } => 96,
        ParametricCurve::Bezier { control_points }
        | ParametricCurve::BSpline { control_points, .. } => {
            (control_points.len() * 24).clamp(64, 384)
        }
        _ => 128,
    }
}

fn segment_intersection(
    a: XYZ<f32>,
    b: XYZ<f32>,
    c: XYZ<f32>,
    d: XYZ<f32>,
    tolerance: f32,
) -> Option<(f32, f32)> {
    let r = b - a;
    let s = d - c;
    let denominator = cross2(r, s);
    if denominator.abs() <= tolerance * 1.0e-3 {
        return None;
    }
    let offset = c - a;
    let u = cross2(offset, s) / denominator;
    let v = cross2(offset, r) / denominator;
    ((-1.0e-5..=1.00001).contains(&u) && (-1.0e-5..=1.00001).contains(&v)).then_some((u, v))
}

/// 仍是Metric采样候选，不认证拓扑相交；原短段门保持，最近点计算只有Geometry一份。
fn segment_closest(a: XYZ<f32>, b: XYZ<f32>, c: XYZ<f32>, d: XYZ<f32>) -> Option<(f32, f32, f32)> {
    let first = b - a;
    let second = d - c;
    if first.dot(first) <= 1.0e-12 || second.dot(second) <= 1.0e-12 {
        return None;
    }
    // 端点约束后须重求另一参数；不能把两条无限线参数各自clamp当有限段最小距离。
    let pair = rcmg_geometry::segment_pair::closest_segment_pair(a, b, c, d);
    Some((
        pair.parameters[0],
        pair.parameters[1],
        pair.squared_distance.sqrt(),
    ))
}

fn clamp_domain(curve: &ParametricCurve, parameter: f32) -> f32 {
    let (start, end) = curve.domain();
    match curve {
        ParametricCurve::Circle { .. }
        | ParametricCurve::Ellipse { .. }
        | ParametricCurve::BSpline { closed: true, .. } => {
            start + (parameter - start).rem_euclid(end - start)
        }
        _ => parameter.clamp(start.min(end), start.max(end)),
    }
}
fn line_parameter_valid(domain: LineParameterDomain, parameter: f32) -> bool {
    match domain {
        LineParameterDomain::Segment => (-1.0e-5..=1.00001).contains(&parameter),
        LineParameterDomain::Ray => parameter >= -1.0e-5,
        LineParameterDomain::Infinite => true,
    }
}
fn line_residual(point: XYZ<f32>, origin: XYZ<f32>, direction: XYZ<f32>) -> f32 {
    cross2(point - origin, direction)
}
fn cross2(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.y - a.y * b.x
}
fn squared_distance(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    let delta = a - b;
    delta.dot(delta)
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod metric_consumer_tests;
#[cfg(test)]
mod metric_segment_tests;
