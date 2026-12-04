//! 唯一结果压实/审计门；面及整行谱系同时组合。
use super::*;
use rcmg_topo::{ExactBRepValidationOptions, compact_exact_solid_brep, validate_exact_brep};
/// 把所有算法策略收敛到同一个原子结果门禁，并保持面谱系与压实后的 ID 对齐。
pub(crate) fn finalize_boolean_result(
    result: ExactBrepBooleanResult,
    tolerance: f32,
) -> Result<ExactBrepBooleanResult, ExactBrepBooleanError> {
    with_planar_merge(result, tolerance, false)
}

pub(super) fn with_planar_merge(
    mut result: ExactBrepBooleanResult,
    tolerance: f32,
    merge_planar: bool,
) -> Result<ExactBrepBooleanResult, ExactBrepBooleanError> {
    let _trace = crate::exact_boolean_trace::stage("result-finalize");
    if result.face_sources.len() != result.topology.faces.len() {
        return Err(invalid_result(
            "face_lineage",
            format!(
                "面谱系数量 {} 与结果面数量 {} 不一致",
                result.face_sources.len(),
                result.topology.faces.len()
            ),
        ));
    }
    if result.topology.solids.is_empty() {
        let _trace = crate::exact_boolean_trace::stage("result-empty-validation");
        let report = validate_exact_brep(
            &result.topology,
            ExactBRepValidationOptions {
                parameter_tolerance: tolerance,
                require_pcurves: true,
                reject_orphans: true,
                allow_nonmanifold: false,
            },
        );
        if !report.is_valid() {
            return Err(invalid_result(
                "empty_result",
                format!("空集仍包含无所有者或无效拓扑: {:?}", report.issues),
            ));
        }
        return Ok(result);
    }

    let source_lineage = core::mem::take(&mut result.face_sources);
    let compaction = {
        let _trace = crate::exact_boolean_trace::stage("result-compaction");
        compact_exact_solid_brep(&mut result.topology)
            .map_err(|error| invalid_result("compaction", error.to_string()))?
    };
    let lineage_trace = crate::exact_boolean_trace::stage("result-lineage");
    let mut compacted_lineage = vec![Vec::new(); result.topology.faces.len()];
    for (old_index, new_face) in compaction.map.faces.iter().enumerate() {
        if let Some(new_face) = new_face {
            compacted_lineage[new_face.0] = source_lineage[old_index].clone();
        }
    }
    result.face_sources = compacted_lineage;
    result
        .retained
        .compact(&compaction.map)
        .map_err(|details| invalid_result("retained_lineage", details))?;
    drop(lineage_trace);
    if merge_planar {
        super::planar_merge::apply(&mut result, tolerance)?;
    }
    crate::exact_boolean_trace::data(format_args!(
        "brep-output faces={} edges={} pcurves={} shells={} solids={}",
        result.topology.faces.len(),
        result.topology.edges.len(),
        result.topology.pcurves.len(),
        result.topology.shells.len(),
        result.topology.solids.len(),
    ));

    let audit = audit_exact_solid(
        &result.topology,
        ExactSolidAuditOptions {
            tolerance,
            expected_solid_count: None,
            ..ExactSolidAuditOptions::default()
        },
    );
    if !audit.is_valid() {
        return Err(invalid_result(
            "solid_audit",
            format!(
                "issues={:?}; topology={:?}; diagnostics={:?}",
                audit.issues, audit.topology.issues, audit.diagnostics
            ),
        ));
    }
    result.audit = Some(audit);
    Ok(result)
}

pub(super) fn invalid_result(stage: &'static str, details: String) -> ExactBrepBooleanError {
    ExactBrepBooleanError::InvalidResult { stage, details }
}
