//! 种子只复用已有 VP-tree，不枚举两面的所有样本组合。
use super::{IntersectionError as Error, Surface, SurfaceSearchOptions, numeric as n};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_spatial::vp_tree::VpMetric;

#[derive(Clone, Copy)]
pub(super) struct Sample<T: FloatScalar> {
    pub point: XYZ<T>,
    pub uv: (T, T),
}
pub(super) struct Distance;
impl<T: FloatScalar + Into<f64>> VpMetric<Sample<T>> for Distance {
    fn distance(&self, a: &Sample<T>, b: &Sample<T>) -> f64 {
        let x = a.point.x.into() - b.point.x.into();
        let y = a.point.y.into() - b.point.y.into();
        let z = a.point.z.into() - b.point.z.into();
        let scale = x.abs().max(y.abs()).max(z.abs());
        if !scale.is_finite() {
            return f64::INFINITY;
        }
        if scale == 0.0 {
            return 0.0;
        }
        rcmg_traits::DifferentiableScalar::sqrt(
            (x / scale).powi(2) + (y / scale).powi(2) + (z / scale).powi(2),
        ) * scale
    }
}
pub(super) fn validate<T: FloatScalar>(
    a: &dyn Surface<T>,
    b: &dyn Surface<T>,
    o: &SurfaceSearchOptions<T>,
) -> Result<usize, Error> {
    n::tolerance(o.tolerance, o.seed_budget)?;
    if let Some(step) = o.step_length {
        n::tolerance(step, 1)?;
    }
    if o.resolution < 2
        || o.branch_budget == 0
        || o.points_per_direction < 2
        || !super::trace::ranges(a, b).into_iter().all(n::valid_range)
    {
        return Err(Error::InvalidInput);
    }
    let count = o
        .resolution
        .checked_mul(o.resolution)
        .ok_or(Error::BudgetExceeded)?;
    let total = count.checked_mul(2).ok_or(Error::BudgetExceeded)?;
    if total > o.sample_budget
        || total > 131072
        || o.seed_budget > 8192
        || o.branch_budget > 256
        || o.points_per_direction > 65536
    {
        return Err(Error::BudgetExceeded);
    }
    Ok(count)
}
pub(super) fn grid<T: FloatScalar>(
    surface: &dyn Surface<T>,
    resolution: usize,
) -> Result<Vec<Sample<T>>, Error> {
    let mut samples = Vec::new();
    samples
        .try_reserve(resolution * resolution)
        .map_err(|_| Error::Allocation)?;
    let (u, v) = surface.parameter_range();
    for i in 0..resolution {
        for j in 0..resolution {
            // 最后一个样本显式取原域端点，避免乘除舍入落出域。
            let at = |r: (T, T), index| {
                if index + 1 == resolution {
                    r.1
                } else {
                    r.0 + (r.1 - r.0) * T::from_f32(index as f32)
                        / T::from_f32((resolution - 1) as f32)
                }
            };
            let uv = (at(u, i), at(v, j));
            let point = surface.evaluate(uv.0, uv.1);
            if !n::vector(point) {
                return Err(Error::NonFinite);
            }
            samples.push(Sample { point, uv });
        }
    }
    Ok(samples)
}
pub(super) fn default_step<T: FloatScalar>(
    a: &[Sample<T>],
    b: &[Sample<T>],
    resolution: usize,
) -> Result<T, Error> {
    let mut lo = a[0].point;
    let mut hi = lo;
    for sample in a.iter().chain(b) {
        for i in 0..3 {
            lo[i] = lo[i].min(sample.point[i]);
            hi[i] = hi[i].max(sample.point[i]);
        }
    }
    let step = n::norm(hi - lo)? / T::from_f32((resolution * 2) as f32);
    n::tolerance(step, 1)?;
    Ok(step)
}
