//! 合成策略测试的预置关系Oracle；不参与产品算法，也不证明任何数值后端。
use super::PlanarCurveIntersection;
use alloc::vec::Vec;
pub(super) fn query_fixture_report(
    hits: Vec<PlanarCurveIntersection>,
    _first: (f32, f32),
    _second: (f32, f32),
) -> rcmg_curve::CurveIntersectionReport<f32> {
    rcmg_curve::CurveIntersectionReport {
        intersections: hits
            .into_iter()
            .map(|hit| rcmg_curve::IntersectionPoint {
                point: rcmg_core::XYZ::new(hit.point[0], hit.point[1], 0.),
                t1: hit.first_parameter,
                t2: Some(hit.second_parameter),
                intersection_type: if hit.tangent {
                    rcmg_curve::IntersectionType::Tangent
                } else {
                    rcmg_curve::IntersectionType::Transversal
                },
            })
            .collect(),
        // 测试用例预置全部关系，包括故意污染的admission负控；不执行搜索算法。
        unresolved: Vec::new(),
        visited_regions: 1,
    }
}
