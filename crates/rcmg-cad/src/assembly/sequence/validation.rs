use super::{AssemblySequence, AssemblyStepId};
use crate::assembly::{ComponentId, ConfigurationId};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 装配序列诊断严重级别。
pub enum AssemblySequenceSeverity {
    /// 不阻止调度的警告。
    Warning,
    /// 阻止调度的错误。
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 装配序列诊断的稳定分类代码。
pub enum AssemblySequenceDiagnosticCode {
    /// 序列名称为空。
    EmptySequenceName,
    /// 工序名称为空。
    EmptyStepName,
    /// 工序稳定标识重复。
    DuplicateStepId,
    /// 前置工序不存在。
    MissingPredecessor,
    /// 工序依赖自身。
    SelfDependency,
    /// 同一前置工序被重复引用。
    DuplicatePredecessor,
    /// 工序依赖图存在环。
    DependencyCycle,
    /// 目标组件不存在。
    MissingComponent,
    /// 同一目标组件被重复引用。
    DuplicateComponent,
    /// 指定装配配置不存在。
    MissingConfiguration,
    /// 预计持续时间非法。
    InvalidDuration,
    /// 必须指定组件的工序缺少目标。
    MissingOperationTarget,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// 单条装配序列校验诊断。
pub struct AssemblySequenceDiagnostic {
    /// 诊断严重级别。
    pub severity: AssemblySequenceSeverity,
    /// 稳定诊断分类代码。
    pub code: AssemblySequenceDiagnosticCode,
    /// 相关工序；序列级诊断为空。
    pub step_id: Option<AssemblyStepId>,
    /// 面向用户的中文诊断。
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// 装配序列完整性和依赖拓扑校验结果。
pub struct AssemblySequenceValidation {
    /// 是否不存在阻断调度的错误。
    pub valid: bool,
    /// 校验成功部分的确定性拓扑顺序。
    pub topological_order: Vec<AssemblyStepId>,
    /// 全部校验诊断。
    pub diagnostics: Vec<AssemblySequenceDiagnostic>,
}

impl AssemblySequence {
    /// 校验引用完整性并生成确定性拓扑顺序。
    pub fn validate(
        &self,
        components: &BTreeSet<ComponentId>,
        configurations: &BTreeSet<ConfigurationId>,
    ) -> AssemblySequenceValidation {
        let mut diagnostics = Vec::new();
        if self.name.trim().is_empty() {
            diagnostics.push(error(
                None,
                AssemblySequenceDiagnosticCode::EmptySequenceName,
                "装配序列名称不能为空",
            ));
        }
        let mut steps = BTreeMap::new();
        for step in &self.steps {
            if steps.insert(step.id, step).is_some() {
                diagnostics.push(error(
                    Some(step.id),
                    AssemblySequenceDiagnosticCode::DuplicateStepId,
                    "装配工序 ID 重复",
                ));
            }
        }
        for step in &self.steps {
            validate_step(step, &steps, components, configurations, &mut diagnostics);
        }
        let order = topological_order(&steps);
        if order.len() != steps.len() {
            diagnostics.push(error(
                None,
                AssemblySequenceDiagnosticCode::DependencyCycle,
                "装配工序前置依赖存在循环",
            ));
        }
        let valid = diagnostics
            .iter()
            .all(|item| item.severity != AssemblySequenceSeverity::Error);
        AssemblySequenceValidation {
            valid,
            topological_order: order,
            diagnostics,
        }
    }
}

fn validate_step(
    step: &super::AssemblyStep,
    steps: &BTreeMap<AssemblyStepId, &super::AssemblyStep>,
    components: &BTreeSet<ComponentId>,
    configurations: &BTreeSet<ConfigurationId>,
    diagnostics: &mut Vec<AssemblySequenceDiagnostic>,
) {
    if step.name.trim().is_empty() {
        diagnostics.push(error(
            Some(step.id),
            AssemblySequenceDiagnosticCode::EmptyStepName,
            "装配工序名称不能为空",
        ));
    }
    if !step.estimated_duration_seconds.is_finite() || step.estimated_duration_seconds < 0.0 {
        diagnostics.push(error(
            Some(step.id),
            AssemblySequenceDiagnosticCode::InvalidDuration,
            "工序预计时长必须是有限非负数",
        ));
    }
    if step.kind.requires_component() && step.component_ids.is_empty() {
        diagnostics.push(error(
            Some(step.id),
            AssemblySequenceDiagnosticCode::MissingOperationTarget,
            "该工序类型至少需要一个组件目标",
        ));
    }
    report_duplicates(
        step.id,
        &step.component_ids,
        AssemblySequenceDiagnosticCode::DuplicateComponent,
        "工序包含重复组件",
        diagnostics,
    );
    report_duplicates(
        step.id,
        &step.predecessors,
        AssemblySequenceDiagnosticCode::DuplicatePredecessor,
        "工序包含重复前置依赖",
        diagnostics,
    );
    for component in &step.component_ids {
        if !components.contains(component) {
            diagnostics.push(error(
                Some(step.id),
                AssemblySequenceDiagnosticCode::MissingComponent,
                "工序引用的组件不存在",
            ));
        }
    }
    if step
        .configuration
        .is_some_and(|id| !configurations.contains(&id))
    {
        diagnostics.push(error(
            Some(step.id),
            AssemblySequenceDiagnosticCode::MissingConfiguration,
            "工序引用的装配配置不存在",
        ));
    }
    for predecessor in &step.predecessors {
        if *predecessor == step.id {
            diagnostics.push(error(
                Some(step.id),
                AssemblySequenceDiagnosticCode::SelfDependency,
                "工序不能依赖自身",
            ));
        } else if !steps.contains_key(predecessor) {
            diagnostics.push(error(
                Some(step.id),
                AssemblySequenceDiagnosticCode::MissingPredecessor,
                "工序引用的前置步骤不存在",
            ));
        }
    }
}

fn topological_order(
    steps: &BTreeMap<AssemblyStepId, &super::AssemblyStep>,
) -> Vec<AssemblyStepId> {
    let mut outgoing = BTreeMap::<AssemblyStepId, Vec<AssemblyStepId>>::new();
    for step in steps.values() {
        for predecessor in step.predecessors.iter().filter(|id| steps.contains_key(id)) {
            outgoing.entry(*predecessor).or_default().push(step.id);
        }
    }
    rcmg_core::directed_graph::topological_order(
        steps.keys().copied(),
        |id| outgoing.get(id).into_iter().flatten().copied(),
        BTreeSet::new(),
    )
    .unwrap_or_else(|_| unreachable!("工序投影仅包含已登记节点"))
    .order
}

fn report_duplicates<T: Ord>(
    step: AssemblyStepId,
    values: &[T],
    code: AssemblySequenceDiagnosticCode,
    message: &str,
    diagnostics: &mut Vec<AssemblySequenceDiagnostic>,
) {
    if values.iter().collect::<BTreeSet<_>>().len() != values.len() {
        diagnostics.push(error(Some(step), code, message));
    }
}

fn error(
    step_id: Option<AssemblyStepId>,
    code: AssemblySequenceDiagnosticCode,
    message: &str,
) -> AssemblySequenceDiagnostic {
    AssemblySequenceDiagnostic {
        severity: AssemblySequenceSeverity::Error,
        code,
        step_id,
        message: message.to_string(),
    }
}
