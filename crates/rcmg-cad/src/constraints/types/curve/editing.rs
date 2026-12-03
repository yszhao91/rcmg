//! 参数曲线的精确编辑运算。

extern crate alloc;

use alloc::{vec, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;

use super::ParametricCurve;

/// 曲线编辑失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveEditError {
    ParameterOutside,
    ClosedCurveRequiresTwoParameters,
    DegenerateCurve,
    UnsupportedClosedSpline,
}

/// 闭合曲线由两个参数切分后要保留的有向分支。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosedCurveSegment {
    /// 保留从第一个参数沿正参数方向到第二个参数的曲线段。
    FirstToSecond,
    /// 保留从第二个参数沿正参数方向返回第一个参数的互补曲线段。
    SecondToFirst,
}

impl fmt::Display for CurveEditError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ParameterOutside => "切分参数必须严格位于曲线参数域内部",
            Self::ClosedCurveRequiresTwoParameters => "闭合曲线需要两个不同切分参数",
            Self::DegenerateCurve => "曲线或切分参数发生退化",
            Self::UnsupportedClosedSpline => "闭合 B-Spline 需要先解除周期闭合后再切分",
        })
    }
}

impl ParametricCurve {
    /// 在参数域内部精确打断一条开放曲线。
    pub fn split_at(&self, parameter: f32) -> Result<(Self, Self), CurveEditError> {
        let (domain_start, domain_end) = self.domain();
        let span = domain_end - domain_start;
        if !parameter.is_finite() || span.abs() <= 1.0e-8 {
            return Err(CurveEditError::DegenerateCurve);
        }
        let ratio = (parameter - domain_start) / span;
        if !(1.0e-5..=1.0 - 1.0e-5).contains(&ratio) {
            return Err(CurveEditError::ParameterOutside);
        }
        match self {
            Self::Line { start, end } => {
                let split = *start * (1.0 - ratio) + *end * ratio;
                Ok((Self::Line { start: *start, end: split }, Self::Line { start: split, end: *end }))
            }
            Self::CircularArc { center, start, end, normal, clockwise } => {
                let split = self.point_at(parameter);
                Ok((
                    Self::CircularArc { center: *center, start: *start, end: split, normal: *normal, clockwise: *clockwise },
                    Self::CircularArc { center: *center, start: split, end: *end, normal: *normal, clockwise: *clockwise },
                ))
            }
            Self::Parabola { vertex, axis, lateral, min_parameter, max_parameter } => Ok((
                Self::Parabola { vertex: *vertex, axis: *axis, lateral: *lateral, min_parameter: *min_parameter, max_parameter: parameter },
                Self::Parabola { vertex: *vertex, axis: *axis, lateral: *lateral, min_parameter: parameter, max_parameter: *max_parameter },
            )),
            Self::Hyperbola { center, major, minor, branch, min_parameter, max_parameter } => Ok((
                Self::Hyperbola { center: *center, major: *major, minor: *minor, branch: *branch, min_parameter: *min_parameter, max_parameter: parameter },
                Self::Hyperbola { center: *center, major: *major, minor: *minor, branch: *branch, min_parameter: parameter, max_parameter: *max_parameter },
            )),
            Self::EllipticArc { center, major, minor, start_angle, end_angle, clockwise } => {
                let directed = if *clockwise {
                    -((*start_angle - *end_angle).rem_euclid(core::f32::consts::TAU))
                } else {
                    (*end_angle - *start_angle).rem_euclid(core::f32::consts::TAU)
                };
                let split = *start_angle + directed * ratio;
                Ok((
                    Self::EllipticArc { center: *center, major: *major, minor: *minor, start_angle: *start_angle, end_angle: split, clockwise: *clockwise },
                    Self::EllipticArc { center: *center, major: *major, minor: *minor, start_angle: split, end_angle: *end_angle, clockwise: *clockwise },
                ))
            }
            Self::Bezier { control_points } => {
                let (left, right) = split_bezier(control_points, ratio);
                Ok((Self::Bezier { control_points: left }, Self::Bezier { control_points: right }))
            }
            Self::RationalQuadratic { start, control, end, weight } => {
                let homogeneous = [
                    Homogeneous::new(*start, 1.0),
                    Homogeneous::new(*control, *weight),
                    Homogeneous::new(*end, 1.0),
                ];
                let (left, right) = split_homogeneous(&homogeneous, ratio);
                Ok((rational_bspline(left), rational_bspline(right)))
            }
            Self::BSpline { degree, control_points, knots, weights, closed } => {
                if *closed { return Err(CurveEditError::UnsupportedClosedSpline); }
                split_bspline(*degree, control_points, knots, weights, parameter)
            }
            Self::Circle { .. } | Self::Ellipse { .. } => {
                Err(CurveEditError::ClosedCurveRequiresTwoParameters)
            }
        }
    }

    /// 使用两个不同参数精确拆分圆或椭圆等闭合解析曲线。
    pub fn split_closed_at(
        &self,
        first_parameter: f32,
        second_parameter: f32,
    ) -> Result<(Self, Self), CurveEditError> {
        if !first_parameter.is_finite() || !second_parameter.is_finite() {
            return Err(CurveEditError::ParameterOutside);
        }
        let tau = core::f32::consts::TAU;
        let first = first_parameter.rem_euclid(tau);
        let second = second_parameter.rem_euclid(tau);
        let span = (second - first).rem_euclid(tau);
        if span <= 1.0e-5 || tau - span <= 1.0e-5 {
            return Err(CurveEditError::DegenerateCurve);
        }
        match self {
            Self::Circle { center, normal, .. } => {
                let first_point = self.point_at(first);
                let second_point = self.point_at(second);
                Ok((
                    Self::CircularArc {
                        center: *center, start: first_point, end: second_point,
                        normal: *normal, clockwise: false,
                    },
                    Self::CircularArc {
                        center: *center, start: second_point, end: first_point,
                        normal: *normal, clockwise: false,
                    },
                ))
            }
            Self::Ellipse { center, major, minor } => Ok((
                Self::EllipticArc {
                    center: *center, major: *major, minor: *minor,
                    start_angle: first, end_angle: second, clockwise: false,
                },
                Self::EllipticArc {
                    center: *center, major: *major, minor: *minor,
                    start_angle: second, end_angle: first, clockwise: false,
                },
            )),
            Self::BSpline { closed: true, .. } => Err(CurveEditError::UnsupportedClosedSpline),
            _ => Err(CurveEditError::ClosedCurveRequiresTwoParameters),
        }
    }

    /// 从闭合解析曲线中显式选择两个参数之间的一条有向分支。
    pub fn closed_segment_between(
        &self,
        first_parameter: f32,
        second_parameter: f32,
        segment: ClosedCurveSegment,
    ) -> Result<Self, CurveEditError> {
        let (first_to_second, second_to_first) =
            self.split_closed_at(first_parameter, second_parameter)?;
        Ok(match segment {
            ClosedCurveSegment::FirstToSecond => first_to_second,
            ClosedCurveSegment::SecondToFirst => second_to_first,
        })
    }

    /// 精确保留两个参数之间的子曲线。
    pub fn segment_between(&self, first: f32, second: f32) -> Result<Self, CurveEditError> {
        if !first.is_finite() || !second.is_finite() { return Err(CurveEditError::ParameterOutside); }
        let (domain_start, domain_end) = self.domain();
        let (start, end) = if first <= second { (first, second) } else { (second, first) };
        let span = domain_end - domain_start;
        if start < domain_start - 1.0e-6 || end > domain_end + 1.0e-6
            || end - start <= span.abs() * 1.0e-5
        { return Err(CurveEditError::ParameterOutside); }
        let start_ratio = (start - domain_start) / span;
        let end_ratio = (end - domain_start) / span;
        match self {
            Self::Line { start: a, end: b } => Ok(Self::Line {
                start: *a * (1.0 - start_ratio) + *b * start_ratio,
                end: *a * (1.0 - end_ratio) + *b * end_ratio,
            }),
            Self::Circle { center, rim: _, normal } => Ok(Self::CircularArc {
                center: *center, start: self.point_at(start), end: self.point_at(end),
                normal: *normal, clockwise: false,
            }),
            Self::CircularArc { center, normal, clockwise, .. } => Ok(Self::CircularArc {
                center: *center, start: self.point_at(start), end: self.point_at(end),
                normal: *normal, clockwise: *clockwise,
            }),
            Self::Ellipse { center, major, minor } => Ok(Self::EllipticArc {
                center: *center, major: *major, minor: *minor,
                start_angle: start, end_angle: end, clockwise: false,
            }),
            Self::EllipticArc { center, major, minor, start_angle, end_angle, clockwise } => {
                let directed = if *clockwise {
                    -((*start_angle - *end_angle).rem_euclid(core::f32::consts::TAU))
                } else { (*end_angle - *start_angle).rem_euclid(core::f32::consts::TAU) };
                Ok(Self::EllipticArc {
                    center: *center, major: *major, minor: *minor,
                    start_angle: *start_angle + directed * start_ratio,
                    end_angle: *start_angle + directed * end_ratio,
                    clockwise: *clockwise,
                })
            }
            Self::Parabola { vertex, axis, lateral, .. } => Ok(Self::Parabola {
                vertex: *vertex, axis: *axis, lateral: *lateral,
                min_parameter: start, max_parameter: end,
            }),
            Self::Hyperbola { center, major, minor, branch, .. } => Ok(Self::Hyperbola {
                center: *center, major: *major, minor: *minor, branch: *branch,
                min_parameter: start, max_parameter: end,
            }),
            Self::Bezier { control_points } => {
                let (before_end, _) = split_bezier(control_points, end_ratio);
                let (_, middle) = split_bezier(&before_end, start_ratio / end_ratio.max(1.0e-12));
                Ok(Self::Bezier { control_points: middle })
            }
            Self::RationalQuadratic { start: a, control, end: b, weight } => {
                let points = [Homogeneous::new(*a, 1.0), Homogeneous::new(*control, *weight), Homogeneous::new(*b, 1.0)];
                let (before_end, _) = split_homogeneous(&points, end_ratio);
                let (_, middle) = split_homogeneous(&before_end, start_ratio / end_ratio.max(1.0e-12));
                Ok(rational_bspline(middle))
            }
            Self::BSpline { closed: true, .. } => Err(CurveEditError::UnsupportedClosedSpline),
            Self::BSpline { .. } => {
                if (start - domain_start).abs() <= 1.0e-6 && (end - domain_end).abs() <= 1.0e-6 { return Ok(self.clone()); }
                let before_end = if (end - domain_end).abs() <= 1.0e-6 { self.clone() } else { self.split_at(end)?.0 };
                if (start - domain_start).abs() <= 1.0e-6 { Ok(before_end) } else { Ok(before_end.split_at(start)?.1) }
            }
        }
    }
}

fn split_bezier(points: &[XYZ<f32>], parameter: f32) -> (Vec<XYZ<f32>>, Vec<XYZ<f32>>) {
    let mut level = points.to_vec();
    let mut left = Vec::with_capacity(points.len());
    let mut right = Vec::with_capacity(points.len());
    left.push(level[0]);
    right.push(level[level.len() - 1]);
    while level.len() > 1 {
        level = level.windows(2).map(|pair| pair[0] * (1.0 - parameter) + pair[1] * parameter).collect();
        left.push(level[0]);
        right.push(level[level.len() - 1]);
    }
    right.reverse();
    (left, right)
}

#[derive(Clone, Copy)]
struct Homogeneous { point: XYZ<f32>, weight: f32 }
impl Homogeneous {
    fn new(point: XYZ<f32>, weight: f32) -> Self { Self { point: point * weight, weight } }
    fn lerp(self, other: Self, t: f32) -> Self {
        Self { point: self.point * (1.0 - t) + other.point * t, weight: self.weight * (1.0 - t) + other.weight * t }
    }
    fn projected(self) -> XYZ<f32> { self.point / self.weight.max(1.0e-12) }
}

fn split_homogeneous(points: &[Homogeneous], parameter: f32) -> (Vec<Homogeneous>, Vec<Homogeneous>) {
    let mut level = points.to_vec(); let mut left = vec![level[0]]; let mut right = vec![level[level.len() - 1]];
    while level.len() > 1 {
        level = level.windows(2).map(|pair| pair[0].lerp(pair[1], parameter)).collect();
        left.push(level[0]); right.push(level[level.len() - 1]);
    }
    right.reverse(); (left, right)
}

fn rational_bspline(points: Vec<Homogeneous>) -> ParametricCurve {
    let degree = points.len() - 1;
    let mut knots = vec![0.0; degree + 1]; knots.extend(vec![1.0; degree + 1]);
    ParametricCurve::BSpline {
        degree,
        control_points: points.iter().map(|point| point.projected()).collect(),
        weights: points.iter().map(|point| point.weight).collect(),
        knots,
        closed: false,
    }
}

fn split_bspline(
    degree: usize,
    points: &[XYZ<f32>],
    knots: &[f32],
    weights: &[f32],
    parameter: f32,
) -> Result<(ParametricCurve, ParametricCurve), CurveEditError> {
    let mut homogeneous = points.iter().zip(weights).map(|(point, weight)| Homogeneous::new(*point, *weight)).collect::<Vec<_>>();
    let mut refined_knots = knots.to_vec();
    let multiplicity = knots.iter().filter(|value| (**value - parameter).abs() <= 1.0e-6).count();
    if multiplicity > degree { return Err(CurveEditError::DegenerateCurve); }
    for _ in multiplicity..degree {
        let span = knot_span(degree, homogeneous.len(), &refined_knots, parameter);
        let mut next = Vec::with_capacity(homogeneous.len() + 1);
        for index in 0..=homogeneous.len() {
            if index <= span - degree { next.push(homogeneous[index]); }
            else if index > span { next.push(homogeneous[index - 1]); }
            else {
                let alpha = (parameter - refined_knots[index])
                    / (refined_knots[index + degree] - refined_knots[index]).max(1.0e-12);
                next.push(homogeneous[index - 1].lerp(homogeneous[index], alpha));
            }
        }
        refined_knots.insert(span + 1, parameter);
        homogeneous = next;
    }
    let first = refined_knots.iter().position(|value| (*value - parameter).abs() <= 1.0e-6).ok_or(CurveEditError::DegenerateCurve)?;
    let split_control = first.saturating_sub(1);
    let left_points = homogeneous[..=split_control].to_vec();
    let right_points = homogeneous[split_control..].to_vec();
    let mut left_knots = refined_knots[..first + degree].to_vec(); left_knots.push(parameter);
    let mut right_knots = vec![parameter]; right_knots.extend_from_slice(&refined_knots[first..]);
    Ok((spline_from_homogeneous(degree, left_points, left_knots), spline_from_homogeneous(degree, right_points, right_knots)))
}

fn knot_span(degree: usize, point_count: usize, knots: &[f32], parameter: f32) -> usize {
    let n = point_count - 1;
    if parameter >= knots[n + 1] { return n; }
    (degree..=n).find(|index| parameter >= knots[*index] && parameter < knots[*index + 1]).unwrap_or(degree)
}

fn spline_from_homogeneous(degree: usize, points: Vec<Homogeneous>, knots: Vec<f32>) -> ParametricCurve {
    ParametricCurve::BSpline {
        degree,
        control_points: points.iter().map(|point| point.projected()).collect(),
        weights: points.iter().map(|point| point.weight).collect(),
        knots,
        closed: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn midpoint_x(curve: &ParametricCurve) -> f32 {
        let (start, end) = curve.domain();
        curve.point_at((start + end) * 0.5).x
    }

    #[test]
    fn closed_circle_segments_are_complementary_and_directional() {
        let circle = ParametricCurve::Circle {
            center: XYZ::new(0.0, 0.0, 0.0),
            rim: XYZ::new(1.0, 0.0, 0.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
        };
        let first = circle.closed_segment_between(
            core::f32::consts::FRAC_PI_2,
            core::f32::consts::PI * 1.5,
            ClosedCurveSegment::FirstToSecond,
        ).expect("正向半圆必须可提取");
        let complement = circle.closed_segment_between(
            core::f32::consts::FRAC_PI_2,
            core::f32::consts::PI * 1.5,
            ClosedCurveSegment::SecondToFirst,
        ).expect("互补半圆必须可提取");

        assert!(midpoint_x(&first) < -0.999);
        assert!(midpoint_x(&complement) > 0.999);
    }
}
