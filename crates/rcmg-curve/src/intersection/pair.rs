//! 唯一曲线对区间搜索；已证分离、容差覆盖和未解决区域分别记录。
use super::{bounds, refine::refine, types::*};
use crate::{operations::Curve, scalar::is_finite};
use alloc::{vec, vec::Vec};
use rcmg_core::FloatScalar;

#[derive(Clone, Copy)]
struct Region<T> {
    ranges: [(T, T); 2],
    depth: usize,
}

/// 用有限默认预算搜索；返回报告而非不区分失败的空列表。
pub fn curve_curve_intersection<T: FloatScalar + Into<f64>>(
    first: &dyn Curve<T>,
    second: &dyn Curve<T>,
    tolerance: T,
) -> Result<CurveIntersectionReport<T>, CurveIntersectionError> {
    curve_curve_intersection_with_options(first, second, CurveIntersectionOptions::new(tolerance))
}

/// 搜索整个原生参数域。完整性仅表示真实交点被保守排除或在几何容差内被候选覆盖。
/// 缺少保守界、参数不可再分或工作预算耗尽时仍返回已找到的点和未解决区域。
pub fn curve_curve_intersection_with_options<T: FloatScalar + Into<f64>>(
    first: &dyn Curve<T>,
    second: &dyn Curve<T>,
    options: CurveIntersectionOptions<T>,
) -> Result<CurveIntersectionReport<T>, CurveIntersectionError> {
    search_ranges(
        first,
        second,
        [first.parameter_range(), second.parameter_range()],
        options,
    )
}

pub(super) fn search_ranges<T: FloatScalar + Into<f64>>(
    first: &dyn Curve<T>,
    second: &dyn Curve<T>,
    ranges: [(T, T); 2],
    options: CurveIntersectionOptions<T>,
) -> Result<CurveIntersectionReport<T>, CurveIntersectionError> {
    if !is_finite(options.geometric_tolerance)
        || options.geometric_tolerance <= T::zero()
        || options
            .parameter_tolerance
            .iter()
            .any(|v| !is_finite(*v) || *v < T::zero())
        || options.maximum_regions == 0
        || options.maximum_depth == 0
        || options.maximum_iterations == 0
        || ranges
            .iter()
            .any(|(a, b)| !is_finite(*a) || !is_finite(*b) || a == b)
    {
        return Err(CurveIntersectionError::InvalidInput);
    }
    let ranges = ranges.map(|(a, b)| (a.min(b), a.max(b)));
    let mut report = CurveIntersectionReport {
        intersections: Vec::new(),
        unresolved: Vec::new(),
        visited_regions: 0,
    };
    let mut pending = vec![Region { ranges, depth: 0 }];
    while let Some(region) = pending.pop() {
        if report.visited_regions == options.maximum_regions {
            unresolved(&mut report, region, UnresolvedReason::RegionBudget);
            for rest in pending {
                unresolved(&mut report, rest, UnresolvedReason::RegionBudget);
            }
            break;
        }
        report.visited_regions += 1;
        let a = bounds::checked(first, region.ranges[0])?;
        let b = bounds::checked(second, region.ranges[1])?;
        let (Some(a), Some(b)) = (a, b) else {
            // 缺证书不等于曲线非法：仍允许同一局部内核给出候选，但区域始终保持未知。
            if let Some(hit) = refine(
                first,
                second,
                region.ranges,
                options.geometric_tolerance,
                options.maximum_iterations,
            )? {
                report.intersections.push(hit);
            }
            unresolved(
                &mut report,
                region,
                UnresolvedReason::MissingConservativeBounds,
            );
            continue;
        };
        let Some(overlap) = bounds::overlap(a, b) else {
            continue;
        };
        let tolerance = options.geometric_tolerance.into();
        if report
            .intersections
            .iter()
            .any(|hit| bounds::covered(overlap, hit.point, tolerance))
        {
            continue;
        }
        if let Some(hit) = refine(
            first,
            second,
            region.ranges,
            options.geometric_tolerance,
            options.maximum_iterations,
        )? {
            // 去重也使用同一覆盖判据；不能删掉提供了独立空间覆盖的候选。
            let point_bounds = (widen(hit.point), widen(hit.point));
            let existing = report
                .intersections
                .iter()
                .position(|old| bounds::covered(point_bounds, old.point, tolerance));
            let index = existing.unwrap_or_else(|| {
                report.intersections.push(hit);
                report.intersections.len() - 1
            });
            if bounds::covered(overlap, report.intersections[index].point, tolerance) {
                continue;
            }
        }
        if region.depth >= options.maximum_depth {
            unresolved(&mut report, region, UnresolvedReason::DepthBudget);
            continue;
        }
        let mids = region
            .ranges
            .map(|(low, high)| low * T::from_f32(0.5) + high * T::from_f32(0.5));
        let can_split = [0, 1].map(|i| {
            let (low, high) = region.ranges[i];
            mids[i] > low && mids[i] < high && high - low > options.parameter_tolerance[i]
        });
        let axis = match can_split {
            [false, false] => {
                unresolved(&mut report, region, UnresolvedReason::ParameterResolution);
                continue;
            }
            [true, false] => 0,
            [false, true] => 1,
            [true, true] => usize::from(bounds::extent(b) > bounds::extent(a)),
        };
        let mut left = Region {
            depth: region.depth + 1,
            ..region
        };
        let mut right = left;
        left.ranges[axis].1 = mids[axis];
        right.ranges[axis].0 = mids[axis];
        pending.push(right);
        pending.push(left);
    }
    Ok(report)
}

fn widen<T: FloatScalar + Into<f64>>(point: rcmg_core::XYZ<T>) -> rcmg_core::XYZ<f64> {
    rcmg_core::XYZ::new(point.x.into(), point.y.into(), point.z.into())
}

fn unresolved<T: FloatScalar>(
    report: &mut CurveIntersectionReport<T>,
    region: Region<T>,
    reason: UnresolvedReason,
) {
    report.unresolved.push(UnresolvedCurveRegion {
        first: region.ranges[0],
        second: region.ranges[1],
        reason,
    });
}
