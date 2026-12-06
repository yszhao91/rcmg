//! 原齐次分割/节点插入；保原权重及native节点，不拥有CAD策略。
use super::super::ParametricCurve;
use super::CurveEditError;
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
pub(super) fn split_bezier(points: &[XYZ<f32>], parameter: f32) -> (Vec<XYZ<f32>>, Vec<XYZ<f32>>) {
    split_polygon(points, |a, b| a * (1.0 - parameter) + b * parameter)
}

fn split_polygon<P: Copy>(points: &[P], interpolate: impl Fn(P, P) -> P) -> (Vec<P>, Vec<P>) {
    let mut scratch = points.to_vec();
    let mut left = points.to_vec();
    let mut right = points.to_vec();
    crate::bezier::split_control_polygon_into(
        points,
        &mut left,
        &mut right,
        &mut scratch,
        interpolate,
    )
    .expect("曲线分割前置保证非空，三个工作区均与输入同长");
    (left, right)
}

#[derive(Clone, Copy)]
pub(super) struct Homogeneous {
    point: XYZ<f32>,
    weight: f32,
}
impl Homogeneous {
    pub(super) fn new(point: XYZ<f32>, weight: f32) -> Self {
        Self {
            point: point * weight,
            weight,
        }
    }
    fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            point: self.point * (1.0 - t) + other.point * t,
            weight: self.weight * (1.0 - t) + other.weight * t,
        }
    }
    fn projected(self) -> XYZ<f32> {
        self.point / self.weight
    }
}

pub(super) fn split_homogeneous(
    points: &[Homogeneous],
    parameter: f32,
) -> (Vec<Homogeneous>, Vec<Homogeneous>) {
    split_polygon(points, |a, b| a.lerp(b, parameter))
}

pub(super) fn rational_bspline(points: Vec<Homogeneous>) -> ParametricCurve {
    let degree = points.len() - 1;
    let mut knots = vec![0.0; degree + 1];
    knots.extend(vec![1.0; degree + 1]);
    ParametricCurve::BSpline {
        degree,
        control_points: points.iter().map(|point| point.projected()).collect(),
        weights: points.iter().map(|point| point.weight).collect(),
        knots,
        closed: false,
    }
}

pub(super) fn split_bspline(
    degree: usize,
    points: &[XYZ<f32>],
    knots: &[f32],
    weights: &[f32],
    parameter: f32,
) -> Result<(ParametricCurve, ParametricCurve), CurveEditError> {
    let mut homogeneous = points
        .iter()
        .zip(weights)
        .map(|(point, weight)| Homogeneous::new(*point, *weight))
        .collect::<Vec<_>>();
    let mut refined_knots = knots.to_vec();
    let multiplicity = knots
        .iter()
        .filter(|value| (**value - parameter).abs() <= 1.0e-6)
        .count();
    if multiplicity > degree {
        return Err(CurveEditError::DegenerateCurve);
    }
    for _ in multiplicity..degree {
        let span =
            crate::spline_basis::knot_span(homogeneous.len(), degree, &refined_knots, parameter);
        let mut next = Vec::with_capacity(homogeneous.len() + 1);
        for index in 0..=homogeneous.len() {
            if index <= span - degree {
                next.push(homogeneous[index]);
            } else if index > span {
                next.push(homogeneous[index - 1]);
            } else {
                let alpha = (parameter - refined_knots[index])
                    / (refined_knots[index + degree] - refined_knots[index]).max(1.0e-12);
                next.push(homogeneous[index - 1].lerp(homogeneous[index], alpha));
            }
        }
        refined_knots.insert(span + 1, parameter);
        homogeneous = next;
    }
    let first = refined_knots
        .iter()
        .position(|value| (*value - parameter).abs() <= 1.0e-6)
        .ok_or(CurveEditError::DegenerateCurve)?;
    let split_control = first.saturating_sub(1);
    let left_points = homogeneous[..=split_control].to_vec();
    let right_points = homogeneous[split_control..].to_vec();
    let mut left_knots = refined_knots[..first + degree].to_vec();
    left_knots.push(parameter);
    let mut right_knots = vec![parameter];
    right_knots.extend_from_slice(&refined_knots[first..]);
    Ok((
        spline_from_homogeneous(degree, left_points, left_knots),
        spline_from_homogeneous(degree, right_points, right_knots),
    ))
}

fn spline_from_homogeneous(
    degree: usize,
    points: Vec<Homogeneous>,
    knots: Vec<f32>,
) -> ParametricCurve {
    ParametricCurve::BSpline {
        degree,
        control_points: points.iter().map(|point| point.projected()).collect(),
        weights: points.iter().map(|point| point.weight).collect(),
        knots,
        closed: false,
    }
}
