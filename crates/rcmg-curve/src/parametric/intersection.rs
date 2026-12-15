//! 二维原参数求交入口；复用共同精化和规范覆盖报告。

extern crate alloc;

mod analytic;
mod implicit_line;
mod line_projection;
mod planar_pair;
mod round_line;
mod self_intersection;

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::ParametricCurve;

impl ParametricCurve {
    /// 检测同一曲线XY投影中分离参数分支的候选，坐标/正容差为m，输出Z=0。
    /// 单调投影之外仍保SelfIntersectionCoverage；未找到点不能作为无自交证明。
    pub fn self_intersections(
        &self,
        tolerance: f32,
    ) -> Result<crate::CurveIntersectionReport<f32>, crate::CurveIntersectionError> {
        self_intersection::intersections(self, tolerance)
    }

    /// 在XY投影中求交原Line两点所定义的线段/射线/整线；返回有限曲线域报告。
    /// line必须是合法非零XY的Line，参数相对原start/end；不接收先窄化的方向。
    /// 非线性分支保留未认证覆盖，不把空候选当作无交；输出Z=0，误差单位为m。
    pub fn intersections_with_line(
        &self,
        line: &ParametricCurve,
        domain: rcmg_geometry::line_incidence::LineParameterDomain,
        tolerance: f32,
    ) -> Result<crate::CurveIntersectionReport<f32, 1>, crate::CurveIntersectionError> {
        implicit_line::query(self, line, domain, tolerance)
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
            control_points.len().saturating_mul(24).clamp(64, 384)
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
    use rcmg_core::XY;
    use rcmg_geometry::line_incidence::{SegmentIntersection2, intersect_segments_2d};
    let xy = |p: XYZ<f32>| XY::new(f64::from(p.x), f64::from(p.y));
    // 只取种子，舍入f64参数不作为拓扑证书；关系算法只归Geometry。
    let _ = tolerance;
    match intersect_segments_2d([xy(a), xy(b)], [xy(c), xy(d)]).ok()? {
        SegmentIntersection2::Point { parameters, .. } => {
            Some((parameters[0] as f32, parameters[1] as f32))
        }
        SegmentIntersection2::Overlap { first, second, .. } => {
            Some((first[0] as f32, second[0] as f32))
        }
        SegmentIntersection2::Disjoint => None,
    }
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

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod metric_consumer_tests;
#[cfg(test)]
mod metric_segment_tests;

#[cfg(test)]
mod metric_refinement_tests;
