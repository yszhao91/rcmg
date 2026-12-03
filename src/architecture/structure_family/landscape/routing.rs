use super::{DeliveryTier, professional_use_case};
use super::{
    PROFESSIONAL_USE_CASES, REQUIRED_STRUCTURE_FAMILIES, ResidencyModel, StructureCapability,
    StructureFamilySpec, StructureUseCase, UpdateModel,
};

/// 结构家族组合路由策略。
///
/// `None` 表示当前路由阶段不限制该维度，真正实例化后端时仍需确定更新与驻留模型。
#[derive(Debug, Clone, Copy)]
pub struct LandscapeRoutingPolicy {
    pub maximum_tier: DeliveryTier,
    pub update_model: Option<UpdateModel>,
    pub residency_model: Option<ResidencyModel>,
}

impl LandscapeRoutingPolicy {
    pub const fn unrestricted() -> Self {
        Self {
            maximum_tier: DeliveryTier::Advanced,
            update_model: None,
            residency_model: None,
        }
    }
}

/// 单项语义能力的候选结构家族。
#[derive(Debug)]
pub struct CapabilityRoute {
    pub capability: StructureCapability,
    pub candidates: Vec<&'static StructureFamilySpec>,
}

impl CapabilityRoute {
    pub fn is_resolved(&self) -> bool {
        !self.candidates.is_empty()
    }
}

/// 一个专业场景的组合路由结果。
///
/// 每项能力分别选择家族，因此不会强迫一个结构承担所有职责。
#[derive(Debug)]
pub struct UseCaseRoutePlan {
    pub use_case: &'static StructureUseCase,
    pub required_routes: Vec<CapabilityRoute>,
    pub optional_routes: Vec<CapabilityRoute>,
}

impl UseCaseRoutePlan {
    pub fn is_complete(&self) -> bool {
        self.required_routes
            .iter()
            .all(CapabilityRoute::is_resolved)
    }

    pub fn unresolved_required(&self) -> impl Iterator<Item = StructureCapability> + '_ {
        self.required_routes
            .iter()
            .filter(|route| !route.is_resolved())
            .map(|route| route.capability)
    }
}

/// 按能力、更新模型、驻留方式和交付等级生成组合候选。
pub fn route_use_case(
    use_case: &'static StructureUseCase,
    policy: LandscapeRoutingPolicy,
) -> UseCaseRoutePlan {
    let required_routes = use_case
        .required
        .iter()
        .copied()
        .map(|capability| route_capability(capability, use_case, policy))
        .collect();
    let optional_routes = use_case
        .optional
        .iter()
        .copied()
        .map(|capability| route_capability(capability, use_case, policy))
        .collect();
    UseCaseRoutePlan {
        use_case,
        required_routes,
        optional_routes,
    }
}

pub fn route_professional_use_case(
    key: &str,
    policy: LandscapeRoutingPolicy,
) -> Option<UseCaseRoutePlan> {
    professional_use_case(key).map(|use_case| route_use_case(use_case, policy))
}

/// 批量生成全部专业场景的路由计划，供架构门禁和能力看板使用。
pub fn route_all_professional_use_cases(policy: LandscapeRoutingPolicy) -> Vec<UseCaseRoutePlan> {
    PROFESSIONAL_USE_CASES
        .iter()
        .map(|use_case| route_use_case(use_case, policy))
        .collect()
}

fn route_capability(
    capability: StructureCapability,
    use_case: &StructureUseCase,
    policy: LandscapeRoutingPolicy,
) -> CapabilityRoute {
    let mut candidates: Vec<_> = REQUIRED_STRUCTURE_FAMILIES
        .iter()
        .filter(|family| family.supports(capability))
        .filter(|family| family.tier <= policy.maximum_tier)
        .filter(|family| accepts_update(family, use_case, policy.update_model))
        .filter(|family| accepts_residency(family, use_case, policy.residency_model))
        .collect();
    candidates.sort_by_key(|family| (family.tier, family.key));
    CapabilityRoute {
        capability,
        candidates,
    }
}

fn accepts_update(
    family: &StructureFamilySpec,
    use_case: &StructureUseCase,
    requested: Option<UpdateModel>,
) -> bool {
    requested.is_none_or(|model| {
        use_case.accepted_updates.contains(&model) && family.update_models.contains(&model)
    })
}

fn accepts_residency(
    family: &StructureFamilySpec,
    use_case: &StructureUseCase,
    requested: Option<ResidencyModel>,
) -> bool {
    requested.is_none_or(|model| {
        use_case.accepted_residencies.contains(&model) && family.residency_models.contains(&model)
    })
}
