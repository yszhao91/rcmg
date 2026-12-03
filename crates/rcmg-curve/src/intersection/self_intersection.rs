//! 旧分段自交范围仍不完整；已搜索片段复用唯一曲线对内核，禁止隐瞒覆盖缺口。
use super::{pair::search_ranges, types::*};
use crate::operations::Curve;
use alloc::vec::Vec;
use rcmg_core::FloatScalar;

/// 返回旧非相邻分段的候选及明确未完成报告。
/// 同段/相邻段、重合区间的完整自交认证尚未实现，调用者不得据此断言无自交。
pub fn curve_self_intersection<T: FloatScalar + Into<f64>>(
    curve: &dyn Curve<T>,
    tolerance: T,
) -> Result<CurveIntersectionReport<T>, CurveIntersectionError> {
    let (a, b) = curve.parameter_range();
    let options = CurveIntersectionOptions::new(tolerance);
    let mut report = CurveIntersectionReport {
        intersections: Vec::new(),
        unresolved: alloc::vec![UnresolvedCurveRegion {
            first: (a, b),
            second: (a, b),
            reason: UnresolvedReason::SelfIntersectionCoverage,
        }],
        visited_regions: 0,
    };
    let step = (b - a) / T::from_f32(20.);
    for i in 0..20 {
        for j in (i + 2)..20 {
            if report.visited_regions >= options.maximum_regions {
                return Ok(report);
            }
            let first = a + step * T::from_f32(i as f32);
            let second = a + step * T::from_f32(j as f32);
            let partial = search_ranges(
                curve,
                curve,
                [(first, first + step), (second, second + step)],
                CurveIntersectionOptions {
                    maximum_regions: options.maximum_regions - report.visited_regions,
                    ..options
                },
            )?;
            report.visited_regions += partial.visited_regions;
            report.intersections.extend(partial.intersections);
            report.unresolved.extend(partial.unresolved);
        }
    }
    Ok(report)
}
