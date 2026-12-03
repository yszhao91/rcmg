//! 有限参数域中的有序预测/校正；周期缝仍显式视作边界，不证明全局完整。
use super::trace_numeric::{Constraint, correct, direction, parameter_step};
use super::{
    IntersectionError as Error, Surface, SurfaceIntersectionSeed, SurfaceSurfaceIntersection,
    SurfaceTraceReport, SurfaceTraceTermination as End, numeric as n,
};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 旧入口仅保留找到的局部段；需要失败语义请使用 checked 追踪接口。
pub fn surface_surface_intersection<T: FloatScalar>(
    first: &dyn Surface<T>,
    second: &dyn Surface<T>,
    seed: SurfaceIntersectionSeed<T>,
    tolerance: T,
    max_steps: usize,
) -> Option<SurfaceSurfaceIntersection<T>> {
    trace_surface_intersection(first, second, seed, tolerance, T::from_f32(0.01), max_steps)
        .ok()
        .map(|r| r.intersection)
}

/// 单向正则追踪；世界步长和容差沿用调用者空间单位。中途错误仍整次返回 Err。
pub fn trace_surface_intersection<T: FloatScalar>(
    first: &dyn Surface<T>,
    second: &dyn Surface<T>,
    seed: SurfaceIntersectionSeed<T>,
    tolerance: T,
    step_length: T,
    max_points: usize,
) -> Result<SurfaceTraceReport<T>, Error> {
    n::tolerance(step_length, max_points)?;
    let x = refine_seed(first, second, seed, tolerance)?;
    let report = walk(
        first,
        second,
        x,
        tolerance,
        step_length,
        max_points,
        T::one(),
    )?;
    if let End::RefinementFailed(error) = report.termination {
        return Err(error);
    }
    Ok(report)
}

pub(super) fn ranges<T: FloatScalar>(a: &dyn Surface<T>, b: &dyn Surface<T>) -> [(T, T); 4] {
    let (au, av) = a.parameter_range();
    let (bu, bv) = b.parameter_range();
    [au, av, bu, bv]
}

pub(super) fn refine_seed<T: FloatScalar>(
    a: &dyn Surface<T>,
    b: &dyn Surface<T>,
    seed: SurfaceIntersectionSeed<T>,
    tolerance: T,
) -> Result<[T; 4], Error> {
    n::tolerance(tolerance, 1)?;
    let ranges = ranges(a, b);
    if !ranges.into_iter().all(n::valid_range) {
        return Err(Error::InvalidInput);
    }
    let x = [
        seed.surface1.0,
        seed.surface1.1,
        seed.surface2.0,
        seed.surface2.1,
    ];
    if !x.into_iter().zip(ranges).all(|(x, r)| n::inside(x, r)) {
        return Err(Error::OutsideDomain);
    }
    let normal = direction(a, b, x)?;
    let p = a.evaluate(x[0], x[1]);
    let q = b.evaluate(x[2], x[3]);
    if !n::vector(p) || !n::vector(q) {
        return Err(Error::NonFinite);
    }
    correct(
        a,
        b,
        x,
        ranges,
        Constraint::Plane {
            anchor: p + (q - p) * T::from_f32(0.5),
            normal,
        },
        tolerance,
    )
}

/// 内部驱动保留已验部分及失败原因；由公开入口决定是否发布局部报告。
#[allow(clippy::too_many_arguments)]
pub(super) fn walk<T: FloatScalar>(
    a: &dyn Surface<T>,
    b: &dyn Surface<T>,
    mut x: [T; 4],
    tolerance: T,
    step_length: T,
    max_points: usize,
    sign: T,
) -> Result<SurfaceTraceReport<T>, Error> {
    n::tolerance(step_length, max_points)?;
    let mut tangent = direction(a, b, x)? * sign;
    let mut data = SurfaceSurfaceIntersection {
        points: Vec::new(),
        params1: Vec::new(),
        params2: Vec::new(),
    };
    let mut termination = End::PointBudget;
    let mut at_boundary = false;
    for count in 0..max_points {
        let point = a.evaluate(x[0], x[1]);
        // 发布使用原evaluate；不能拿另一路jet.position的残差代替公开点的证据。
        if n::norm(point - b.evaluate(x[2], x[3]))? > tolerance {
            if data.points.is_empty() {
                return Err(Error::NoConvergence);
            }
            termination = End::RefinementFailed(Error::NoConvergence);
            break;
        }
        data.points.try_reserve(1).map_err(|_| Error::Allocation)?;
        data.params1.try_reserve(1).map_err(|_| Error::Allocation)?;
        data.params2.try_reserve(1).map_err(|_| Error::Allocation)?;
        data.points.push(point);
        data.params1.push((x[0], x[1]));
        data.params2.push((x[2], x[3]));
        if at_boundary {
            termination = End::ParameterBoundary;
            break;
        }
        if count + 1 == max_points {
            break;
        }
        match advance(a, b, x, tangent, tolerance, step_length) {
            Ok(Some((next, dir, boundary))) => {
                x = next;
                tangent = dir;
                at_boundary = boundary;
            }
            Ok(None) => {
                termination = End::ParameterBoundary;
                break;
            }
            Err(Error::Allocation) => return Err(Error::Allocation),
            Err(error) => {
                termination = End::RefinementFailed(error);
                break;
            }
        }
    }
    Ok(SurfaceTraceReport {
        intersection: data,
        termination,
    })
}

type Advance<T> = Option<([T; 4], XYZ<T>, bool)>;
fn advance<T: FloatScalar>(
    a: &dyn Surface<T>,
    b: &dyn Surface<T>,
    x: [T; 4],
    previous: XYZ<T>,
    tolerance: T,
    step_length: T,
) -> Result<Advance<T>, Error> {
    let ranges = ranges(a, b);
    let point = a.evaluate(x[0], x[1]);
    let mut tangent = direction(a, b, x)?;
    if tangent.dot(previous) < T::zero() {
        tangent *= T::zero() - T::one();
    }
    let da = parameter_step(a, (x[0], x[1]), tangent)?;
    let db = parameter_step(b, (x[2], x[3]), tangent)?;
    let velocities = [da[0], da[1], db[0], db[1]];
    let mut step = step_length;
    let mut boundary = None;
    for i in 0..4 {
        let target = if velocities[i] > T::zero() {
            ranges[i].1
        } else {
            ranges[i].0
        };
        if velocities[i] != T::zero() {
            let limit = (target - x[i]) / velocities[i];
            if limit <= step {
                step = limit;
                boundary = Some((i, target));
            }
        }
    }
    if step <= T::zero() {
        return Ok(None);
    }
    let mut failure = Error::NoConvergence;
    for attempt in 0..12 {
        let guess =
            core::array::from_fn(|i| (x[i] + velocities[i] * step).clamp(ranges[i].0, ranges[i].1));
        let constraint = match boundary.filter(|_| attempt == 0) {
            Some((index, value)) => Constraint::Boundary {
                index,
                value,
                scale: T::one() / velocities[index].abs(),
            },
            None => Constraint::Plane {
                anchor: point + tangent * step,
                normal: tangent,
            },
        };
        match correct(a, b, guess, ranges, constraint, tolerance) {
            Ok(next) if n::norm(a.evaluate(next[0], next[1]) - point)? > T::zero() => {
                return Ok(Some((next, tangent, boundary.is_some() && attempt == 0)));
            }
            Ok(_) => {}
            Err(Error::NonFinite) => return Err(Error::NonFinite),
            Err(error) => failure = error,
        }
        step = step * T::from_f32(0.5);
    }
    Err(failure)
}
