//! 专业场景到叶级结构后端的交付门禁。

use std::collections::BTreeMap;

use super::{
    scenario::{RCMG_STRUCTURE_SCENARIO_CATALOG, StructureScenario, structure_scenario},
    types::StructureRole,
};

/// 一个职责在叶级 catalog 中的后端数量。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StructureRoleDeliveryCounts {
    /// 可生产使用的后端数。
    pub available: usize,
    /// 实验后端数。
    pub experimental: usize,
    /// 规划后端数。
    pub planned: usize,
}

impl StructureRoleDeliveryCounts {
    /// 按策略判断是否至少存在一个可交付后端。
    pub const fn is_delivered(self, allow_experimental: bool) -> bool {
        self.available > 0 || (allow_experimental && self.experimental > 0)
    }
}

/// 由叶级 catalog 适配器实现，职责层不反向依赖任何领域 crate。
pub trait StructureRoleDeliveryResolver {
    /// 返回指定职责在叶级目录中的交付数量。
    fn delivery_counts(&self, role: StructureRole) -> StructureRoleDeliveryCounts;
}

/// 专业场景的交付策略。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StructureScenarioDeliveryPolicy {
    /// 原型阶段可允许实验后端满足必需职责，生产门禁必须关闭。
    pub allow_experimental_required: bool,
}

/// 一个职责在场景交付报告中的状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureScenarioRoleDelivery {
    /// 被审核的稳定职责。
    pub role: StructureRole,
    /// 该职责是否阻塞场景交付。
    pub required: bool,
    /// 职责的真实后端交付数量。
    pub counts: StructureRoleDeliveryCounts,
    /// 当前策略下该职责是否已交付。
    pub delivered: bool,
}

/// 场景级结构后端交付报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureScenarioDeliveryReport {
    /// 被审核的专业场景。
    pub scenario: StructureScenario,
    /// 场景内所有必需和可选职责状态。
    pub roles: Vec<StructureScenarioRoleDelivery>,
    /// 尚未交付的必需职责。
    pub missing_required_roles: Vec<StructureRole>,
    /// 尚未交付的可选职责。
    pub missing_optional_roles: Vec<StructureRole>,
}

impl StructureScenarioDeliveryReport {
    /// 只有全部必需职责均有可接受后端，场景才可交付。
    pub fn is_deliverable(&self) -> bool {
        self.missing_required_roles.is_empty()
    }
}

/// 场景交付审计错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureScenarioDeliveryError {
    /// 请求了场景目录中不存在的场景。
    UnknownScenario(StructureScenario),
}

/// 一个缺失职责阻塞的全部专业场景。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureRoleScenarioBlockers {
    /// 阻塞场景交付的职责。
    pub role: StructureRole,
    /// 被该职责阻塞的全部场景。
    pub scenarios: Vec<StructureScenario>,
}

/// RCMG 专业场景组合的整体交付报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureScenarioPortfolioReport {
    /// 全部专业场景的逐项报告。
    pub scenarios: Vec<StructureScenarioDeliveryReport>,
    /// 按职责聚合的场景阻塞关系。
    pub blocking_roles: Vec<StructureRoleScenarioBlockers>,
}

impl StructureScenarioPortfolioReport {
    /// 全部场景均通过必需职责门禁时，专业场景组合才可交付。
    pub fn is_deliverable(&self) -> bool {
        self.scenarios
            .iter()
            .all(StructureScenarioDeliveryReport::is_deliverable)
    }

    /// 返回被必需职责阻塞的场景数量。
    pub fn blocked_scenario_count(&self) -> usize {
        self.scenarios
            .iter()
            .filter(|report| !report.is_deliverable())
            .count()
    }
}

/// 使用叶级解析器审核一个专业场景的真实交付能力。
pub fn audit_structure_scenario_delivery(
    scenario: StructureScenario,
    resolver: &impl StructureRoleDeliveryResolver,
    policy: StructureScenarioDeliveryPolicy,
) -> Result<StructureScenarioDeliveryReport, StructureScenarioDeliveryError> {
    let descriptor = structure_scenario(scenario)
        .ok_or(StructureScenarioDeliveryError::UnknownScenario(scenario))?;
    let mut roles =
        Vec::with_capacity(descriptor.required_roles.len() + descriptor.optional_roles.len());
    let mut missing_required_roles = Vec::new();
    let mut missing_optional_roles = Vec::new();

    for (required, role) in descriptor
        .required_roles
        .iter()
        .map(|role| (true, *role))
        .chain(descriptor.optional_roles.iter().map(|role| (false, *role)))
    {
        let counts = resolver.delivery_counts(role);
        let delivered = counts.is_delivered(!required || policy.allow_experimental_required);
        if !delivered && required {
            missing_required_roles.push(role);
        } else if !delivered {
            missing_optional_roles.push(role);
        }
        roles.push(StructureScenarioRoleDelivery {
            role,
            required,
            counts,
            delivered,
        });
    }

    Ok(StructureScenarioDeliveryReport {
        scenario,
        roles,
        missing_required_roles,
        missing_optional_roles,
    })
}

/// 一次审核全部专业场景，并按缺失职责聚合阻塞原因。
pub fn audit_structure_scenario_portfolio(
    resolver: &impl StructureRoleDeliveryResolver,
    policy: StructureScenarioDeliveryPolicy,
) -> Result<StructureScenarioPortfolioReport, StructureScenarioDeliveryError> {
    let mut scenarios = Vec::with_capacity(RCMG_STRUCTURE_SCENARIO_CATALOG.len());
    let mut blockers = BTreeMap::<StructureRole, Vec<StructureScenario>>::new();
    for descriptor in RCMG_STRUCTURE_SCENARIO_CATALOG {
        let report = audit_structure_scenario_delivery(descriptor.scenario, resolver, policy)?;
        for role in &report.missing_required_roles {
            blockers.entry(*role).or_default().push(descriptor.scenario);
        }
        scenarios.push(report);
    }
    let blocking_roles = blockers
        .into_iter()
        .map(|(role, scenarios)| StructureRoleScenarioBlockers { role, scenarios })
        .collect();
    Ok(StructureScenarioPortfolioReport {
        scenarios,
        blocking_roles,
    })
}
