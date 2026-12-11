//! 完整界细分曲线—平面搜索；同侧端点不能排除区域，未完成域必须返回。
mod evaluation;
mod refinement;
use super::{bounds, types::*};
use crate::{operations::Curve, scalar::is_finite};
use alloc::{vec, vec::Vec};
use evaluation::PlaneEvaluation;
use rcmg_core::FloatScalar;
use rcmg_geometry::Plane;

/// 以m容差和有限默认预算搜索；结果的唯一原生参数轴属于曲线，不给平面伪造参数。
/// 未解决域不等于无交，空间覆盖不认证根数、重根阶或重合拓扑。
pub fn curve_plane_intersection<T: FloatScalar + Into<f64>>(
    curve: &dyn Curve<T>,
    plane: &Plane<T>,
    tolerance: T,
) -> Result<CurveIntersectionReport<T, 1>, CurveIntersectionError> {
    curve_plane_intersection_with_options(curve, plane, CurveIntersectionOptions::new(tolerance))
}

/// 完整参数域的向外界搜索。只有保守平面投影不含零才可排除区域。
/// 原生参数阈值、最大访问域/深度及每域候选细分预算分别保留，不混为世界长度。
pub fn curve_plane_intersection_with_options<T: FloatScalar + Into<f64>>(
    curve: &dyn Curve<T>,
    plane: &Plane<T>,
    options: CurveIntersectionOptions<T, 1>,
) -> Result<CurveIntersectionReport<T, 1>, CurveIntersectionError> {
    let (a, b) = curve.parameter_range();
    if !is_finite(options.geometric_tolerance)
        || options.geometric_tolerance <= T::zero()
        || options
            .parameter_tolerance
            .iter()
            .any(|t| !is_finite(*t) || *t < T::zero())
        || options.maximum_regions == 0
        || options.maximum_depth == 0
        || options.maximum_iterations == 0
        || !is_finite(a)
        || !is_finite(b)
        || a == b
    {
        return Err(CurveIntersectionError::InvalidInput);
    }
    let evaluator = PlaneEvaluation::new(plane)?;
    let mut report = CurveIntersectionReport {
        intersections: Vec::new(),
        unresolved: Vec::new(),
        visited_regions: 0,
    };
    let mut pending = vec![((a.min(b), a.max(b)), 0usize)];
    while let Some((range, depth)) = pending.pop() {
        if report.visited_regions == options.maximum_regions {
            unresolved(&mut report, range, UnresolvedReason::RegionBudget);
            for (range, _) in pending {
                unresolved(&mut report, range, UnresolvedReason::RegionBudget);
            }
            break;
        }
        report.visited_regions += 1;
        let bound = bounds::checked(curve, range)?;
        if let Some(bound) = bound {
            if !evaluator.project(bound).contains_zero() {
                continue;
            }
            if report
                .intersections
                .iter()
                .any(|p| bounds::covered(bound, p.point, options.geometric_tolerance.value()))
            {
                continue;
            }
        }
        // 已发布native参数仍在本域时先继续界细分，避免相切端点旁重复发布近零样点。
        // 不能因此关闭整个域；其它根会在不含该参数的子域独立提出。
        let has_candidate = report
            .intersections
            .iter()
            .any(|hit| hit.t1 >= range.0 && hit.t1 <= range.1);
        if let Some(hit) = if has_candidate {
            None
        } else {
            refinement::candidate(
                curve,
                &evaluator,
                range,
                options.geometric_tolerance.value(),
                options.maximum_iterations,
            )?
        } {
            if !report.intersections.iter().any(|p| {
                bounds::covered(
                    bounds::point(hit.point),
                    p.point,
                    options.geometric_tolerance.value(),
                )
            }) {
                report.intersections.push(hit);
            }
            if bound.is_some_and(|bound| {
                report
                    .intersections
                    .iter()
                    .any(|p| bounds::covered(bound, p.point, options.geometric_tolerance.value()))
            }) {
                continue;
            }
        }
        let Some(_) = bound else {
            unresolved(
                &mut report,
                range,
                UnresolvedReason::MissingConservativeBounds,
            );
            continue;
        };
        if depth >= options.maximum_depth {
            unresolved(&mut report, range, UnresolvedReason::DepthBudget);
            continue;
        }
        let middle = T::from_f64(range.0.value().midpoint(range.1.value()));
        if middle <= range.0
            || middle >= range.1
            || range.1 - range.0 <= options.parameter_tolerance[0]
        {
            unresolved(&mut report, range, UnresolvedReason::ParameterResolution);
            continue;
        }
        pending.push(((middle, range.1), depth + 1));
        pending.push(((range.0, middle), depth + 1));
    }
    Ok(report)
}
fn unresolved<T: FloatScalar>(
    report: &mut CurveIntersectionReport<T, 1>,
    range: (T, T),
    reason: UnresolvedReason,
) {
    report.unresolved.push(UnresolvedCurveRegion {
        ranges: [range],
        reason,
    });
}
