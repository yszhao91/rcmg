//! 同一Hermite/原Bezier求值与累计预算；拒绝面板不分配Bezier控制点。
use super::{CubicOffsetOptions, CurveOffsetApproximation, jet::offset_jet};
use crate::{OffsetError, ParametricCurve, offset::interpolate, scalar::is_finite};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ, reduction::norm};
#[derive(Clone, Copy)]
struct Sample<T> {
    t: T,
    point: XYZ<T>,
    first: XYZ<T>,
}
struct Fitter<'a, T: FloatScalar, K> {
    curve: &'a ParametricCurve<T>,
    distance: T,
    options: CubicOffsetOptions<T>,
    control: K,
    output: CurveOffsetApproximation<T>,
}
impl<T: FloatScalar, K: FnMut(usize) -> bool> Fitter<'_, T, K> {
    fn at(&mut self, t: T) -> Result<Sample<T>, OffsetError> {
        if self.output.evaluations >= self.options.max_evaluations {
            return Err(OffsetError::EvaluationBudget);
        }
        if !(self.control)(self.output.evaluations) {
            return Err(OffsetError::Cancelled);
        }
        self.output.evaluations += 1;
        let (point, first) = offset_jet(self.curve, t, self.distance)?;
        Ok(Sample { t, point, first })
    }
    fn interior(&mut self, a: T, b: T, ratio: T) -> Result<Sample<T>, OffsetError> {
        let t = interpolate(a, b, ratio);
        if !is_finite(t) || t <= a || t >= b {
            return Err(OffsetError::NumericResolution);
        }
        self.at(t)
    }
    fn refine(
        &mut self,
        a: Sample<T>,
        known_middle: Option<Sample<T>>,
        b: Sample<T>,
        depth: u8,
    ) -> Result<(), OffsetError> {
        let h = (b.t - a.t) / T::from_f64(3.0);
        if !is_finite(h) || h <= T::ZERO {
            return Err(OffsetError::NumericRange);
        }
        let controls = [
            a.point,
            a.point + a.first * h,
            b.point - b.first * h,
            b.point,
        ];
        if controls
            .iter()
            .any(|p| [p.x, p.y, p.z].into_iter().any(|v| !is_finite(v)))
        {
            return Err(OffsetError::NumericRange);
        }
        let middle = match known_middle {
            Some(value) => value,
            None => self.interior(a.t, b.t, T::from_f64(0.5))?,
        };
        let left = self.interior(a.t, middle.t, T::from_f64(0.5))?;
        let right = self.interior(middle.t, b.t, T::from_f64(0.5))?;
        let mut error = T::ZERO;
        for (sample, ratio) in [
            (left, T::from_f64(0.25)),
            (middle, T::from_f64(0.5)),
            (right, T::from_f64(0.75)),
        ] {
            let estimate = crate::interpolation::bezier_cubic(
                controls[0],
                controls[1],
                controls[2],
                controls[3],
                ratio,
            );
            let d = sample.point - estimate;
            let residual = norm([d.x, d.y, d.z].into_iter());
            if !is_finite(residual) {
                return Err(OffsetError::NumericRange);
            }
            error = error.max(residual);
        }
        if error <= self.options.tolerance {
            if self.output.segments.len() >= self.options.max_output_points / 4 {
                return Err(OffsetError::PointBudget);
            }
            let mut points = Vec::new();
            points
                .try_reserve_exact(4)
                .map_err(|_| OffsetError::Allocation)?;
            points.extend(controls);
            self.output
                .segments
                .try_reserve(1)
                .map_err(|_| OffsetError::Allocation)?;
            self.output
                .parameter_ranges
                .try_reserve(1)
                .map_err(|_| OffsetError::Allocation)?;
            self.output.segments.push(ParametricCurve::Bezier {
                control_points: points,
            });
            self.output.parameter_ranges.push((a.t, b.t));
            self.output.maximum_error = self.output.maximum_error.max(error);
            Ok(())
        } else if depth == 0 {
            Err(OffsetError::DepthLimit)
        } else {
            // 已有端点/中点/四分点直接传递，每个子面板只新算两个八分点。
            self.refine(a, Some(left), middle, depth - 1)?;
            self.refine(middle, Some(right), b, depth - 1)
        }
    }
}
pub(super) fn approximate<T: FloatScalar>(
    curve: &ParametricCurve<T>,
    distance: T,
    options: CubicOffsetOptions<T>,
    control: impl FnMut(usize) -> bool,
    seeds: usize,
) -> Result<CurveOffsetApproximation<T>, OffsetError> {
    let (start, end) = curve.domain();
    let mut fitter = Fitter {
        curve,
        distance,
        options,
        control,
        output: CurveOffsetApproximation {
            segments: Vec::new(),
            parameter_ranges: Vec::new(),
            maximum_error: T::ZERO,
            evaluations: 0,
        },
    };
    let mut first = fitter.at(start)?;
    for i in 0..seeds {
        let t = interpolate(start, end, T::from_f64((i + 1) as f64 / seeds as f64));
        if t <= first.t {
            return Err(OffsetError::NumericResolution);
        }
        let last = fitter.at(t)?;
        fitter.refine(first, None, last, options.max_depth)?;
        first = last;
    }
    Ok(fitter.output)
}
