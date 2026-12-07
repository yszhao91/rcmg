//! 读取原求解器的导数诊断，不计算或伪造AD来源/计数。
use rcmg_cad::constraints::SolveResult;
use serde_json::{Value, json};

pub(super) fn append(summary: &mut Value, result: &SolveResult) {
    summary["jacobian_diagnostics"]=json!(result.jacobian_diagnostics.iter().map(|d|json!({
        "source":format!("{:?}",d.effective_source),"automatic_evaluations":d.automatic_evaluations,
        "finite_difference_evaluations":d.finite_difference_evaluations,"degradation_reason":d.degradation_reason.as_ref().map(|r|format!("{r:?}"))
    })).collect::<Vec<_>>());
    summary["hessian_diagnostics"]=json!(result.hessian_diagnostics.iter().map(|d|json!({
        "sources":d.sources.iter().map(|s|format!("{s:?}")).collect::<Vec<_>>(),
        "exact_evaluations":d.exact_evaluations,"finite_difference_evaluations":d.finite_difference_evaluations
    })).collect::<Vec<_>>());
}
