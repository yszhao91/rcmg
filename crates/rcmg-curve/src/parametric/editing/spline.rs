//! 原齐次分割/节点插入；保相对权重及native节点，不拥有CAD策略。
use super::super::ParametricCurve;
use super::CurveEditError;
use alloc::{vec, vec::Vec};
use rcmg_core::{FloatScalar, XYZ};

pub(super) fn split_bezier<T: FloatScalar>(
    points: &[XYZ<T>],
    parameter: T,
) -> (Vec<XYZ<T>>, Vec<XYZ<T>>) {
    split_polygon(points, |a, b| a * (T::ONE - parameter) + b * parameter)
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

/// 齐次点只保存相对于同一局部原点的加权坐标，防大平移乘大权重溢出。
#[derive(Clone, Copy)]
pub(super) struct Homogeneous<T> {
    point: XYZ<T>,
    weight: T,
}
impl<T: FloatScalar> Homogeneous<T> {
    pub(super) fn new(local: XYZ<T>, weight: T) -> Self {
        Self {
            point: local * weight,
            weight,
        }
    }
    fn lerp(self, other: Self, t: T) -> Self {
        Self {
            point: self.point * (T::ONE - t) + other.point * t,
            weight: self.weight * (T::ONE - t) + other.weight * t,
        }
    }
    fn projected(self, origin: XYZ<T>) -> XYZ<T> {
        origin + self.point / self.weight
    }
}
pub(super) fn split_homogeneous<T: FloatScalar>(
    points: &[Homogeneous<T>],
    parameter: T,
) -> (Vec<Homogeneous<T>>, Vec<Homogeneous<T>>) {
    split_polygon(points, |a, b| a.lerp(b, parameter))
}
pub(super) fn rational_bspline<T: FloatScalar>(
    points: Vec<Homogeneous<T>>,
    origin: XYZ<T>,
) -> ParametricCurve<T> {
    let degree = points.len() - 1;
    let mut knots = vec![T::ZERO; degree + 1];
    knots.extend(vec![T::ONE; degree + 1]);
    spline_from_homogeneous(degree, points, knots, origin)
}

pub(super) fn split_bspline<T: FloatScalar>(
    degree: usize,
    points: &[XYZ<T>],
    knots: &[T],
    weights: &[T],
    parameter: T,
) -> Result<(ParametricCurve<T>, ParametricCurve<T>), CurveEditError> {
    let origin = points[0];
    let weight_scale = weights.iter().copied().fold(T::ZERO, |a, b| a.max(b));
    let mut homogeneous = points
        .iter()
        .zip(weights)
        .map(|(point, weight)| Homogeneous::new(*point - origin, *weight / weight_scale))
        .collect::<Vec<_>>();
    let mut refined_knots = knots.to_vec();
    // 原生节点的精确相等才表示重复；不能拿固定1e-6合并两个合法窄span。
    let multiplicity = knots.iter().filter(|value| **value == parameter).count();
    if multiplicity > degree + 1 {
        return Err(CurveEditError::DegenerateCurve);
    }
    for current_multiplicity in multiplicity..degree {
        let span =
            crate::spline_basis::knot_span(homogeneous.len(), degree, &refined_knots, parameter);
        let mut next = Vec::with_capacity(homogeneous.len() + 1);
        // Boehm单次节点插入：重复节点之后的控制点直接搬移，不参与零分母混合。
        for index in 0..=homogeneous.len() {
            if index <= span - degree {
                next.push(homogeneous[index]);
            } else if index > span - current_multiplicity {
                next.push(homogeneous[index - 1]);
            } else {
                let denominator = refined_knots[index + degree] - refined_knots[index];
                if denominator <= T::ZERO || !crate::scalar::is_finite(denominator) {
                    return Err(CurveEditError::NumericRange);
                }
                let alpha = (parameter - refined_knots[index]) / denominator;
                next.push(homogeneous[index - 1].lerp(homogeneous[index], alpha));
            }
        }
        refined_knots.insert(span + 1, parameter);
        homogeneous = next;
    }
    let first = refined_knots
        .iter()
        .position(|value| *value == parameter)
        .ok_or(CurveEditError::DegenerateCurve)?;
    // p+1重节点有真正左右不连续；保留两份端点，不能偷焊为一控制点。
    let (left_points, right_points, left_knots, right_knots) = if multiplicity == degree + 1 {
        (
            homogeneous[..first].to_vec(),
            homogeneous[first..].to_vec(),
            refined_knots[..first + degree + 1].to_vec(),
            refined_knots[first..].to_vec(),
        )
    } else {
        let split_control = first - 1;
        let mut left_knots = refined_knots[..first + degree].to_vec();
        left_knots.push(parameter);
        let mut right_knots = vec![parameter];
        right_knots.extend_from_slice(&refined_knots[first..]);
        (
            homogeneous[..=split_control].to_vec(),
            homogeneous[split_control..].to_vec(),
            left_knots,
            right_knots,
        )
    };
    Ok((
        spline_from_homogeneous(degree, left_points, left_knots, origin),
        spline_from_homogeneous(degree, right_points, right_knots, origin),
    ))
}
fn spline_from_homogeneous<T: FloatScalar>(
    degree: usize,
    points: Vec<Homogeneous<T>>,
    knots: Vec<T>,
    origin: XYZ<T>,
) -> ParametricCurve<T> {
    ParametricCurve::BSpline {
        degree,
        control_points: points.iter().map(|point| point.projected(origin)).collect(),
        weights: points.iter().map(|point| point.weight).collect(),
        knots,
        closed: false,
    }
}
