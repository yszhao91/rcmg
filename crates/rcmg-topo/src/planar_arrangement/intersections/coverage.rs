//! 查询覆盖只从本次Records投影；组件复用时不得保留被删除来源的旧诊断。
use super::*;
pub(in crate::planar_arrangement) fn append<I: Clone + Ord, C>(
    inputs: &[PlanarCurveInput<I, C>],
    records: &PlanarIntersectionRecords<I>,
    diagnostics: &mut Vec<PlanarDiagnostic<I>>,
) {
    for ((a, b), quality) in &records.query_coverage {
        if !inputs
            .iter()
            .any(|input| &input.source_id == a || &input.source_id == b)
        {
            continue;
        }
        let mut diagnostic = match quality {
            Ok(ranges) => PlanarDiagnostic::warning(
                PlanarDiagnosticCode::IntersectionQuery,
                format!("曲线求交尚有未认证原生区间: {ranges:?}"),
                if a == b {
                    vec![a.clone()]
                } else {
                    vec![a.clone(), b.clone()]
                },
                None,
            ),
            Err(error) => PlanarDiagnostic::error(
                PlanarDiagnosticCode::IntersectionQuery,
                format!("曲线求交失败: {error}"),
                if a == b {
                    vec![a.clone()]
                } else {
                    vec![a.clone(), b.clone()]
                },
                None,
            ),
        };
        diagnostic.intersection_query = Some(quality.clone());
        diagnostics.push(diagnostic);
    }
}
