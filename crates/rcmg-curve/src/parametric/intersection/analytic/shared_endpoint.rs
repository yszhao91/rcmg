//! 曲线候选的精确原端点保真适配；真实关系只有 geometry 的一个实现。
use rcmg_core::XYZ;
use rcmg_geometry::line_incidence::{LineIncidence, certify_line_incidence_f32};

use super::CurveIntersection;

/// 只将已存在的共同原端点及精确局部 0/1 证书投影回曲线候选。
/// None 表示本保真子合同未适用，调用者继续原候选算法，不当成 Disjoint。
pub(super) fn intersection(
    a: XYZ<f32>,
    b: XYZ<f32>,
    c: XYZ<f32>,
    d: XYZ<f32>,
) -> Option<CurveIntersection> {
    if [a, b, c, d]
        .into_iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
    {
        return None;
    }
    let common = [a, b].into_iter().find(|p| *p == c || *p == d)?;
    let LineIncidence::Point(hit) =
        certify_line_incidence_f32([[a.x, a.y], [b.x, b.y]], [[c.x, c.y], [d.x, d.y]]).ok()?
    else {
        return None;
    };
    let parameter = |at: usize| {
        let interval = hit.parameters[at];
        let value = interval.lower();
        (interval.upper() == value && (value == 0. || value == 1.)).then_some(value as f32)
    };
    for (interval, value) in hit.point.into_iter().zip([common.x, common.y]) {
        if interval.lower() != f64::from(value) || interval.upper() != f64::from(value) {
            return None;
        }
    }
    Some(CurveIntersection {
        point: common,
        parameter_a: parameter(0)?,
        parameter_b: parameter(1)?,
        tangent: false,
    })
}
