//! 基础结构族目录查询。

use super::{
    LeafCatalogState, RCMG_STRUCTURE_CATALOG, StructureAuthority, StructureCapability,
    StructureDomain, StructureFamilyDescriptor, StructureMaturity, StructureUpdateModel,
};

/// 场景对基础结构的能力需求，不暴露具体算法名称。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureRequirement<'a> {
    /// 可选的正交能力域限制。
    pub domain: Option<StructureDomain>,
    /// 候选结构族必须同时满足的能力集合。
    pub required_capabilities: &'a [StructureCapability],
    /// 可选的权威性限制。
    pub authority: Option<StructureAuthority>,
    /// 可选的更新模型限制。
    pub update_model: Option<StructureUpdateModel>,
    /// 候选结构族允许的最低成熟度。
    pub minimum_maturity: StructureMaturity,
}

impl<'a> StructureRequirement<'a> {
    /// 创建一个仅由能力集合约束的需求。
    pub const fn capabilities(required_capabilities: &'a [StructureCapability]) -> Self {
        Self {
            domain: None,
            required_capabilities,
            authority: None,
            update_model: None,
            minimum_maturity: StructureMaturity::Planned,
        }
    }
}

/// 结构目录的交付概览，可直接提供给诊断、CLI 和 AI 工具。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StructureCatalogSummary {
    /// 根目录中的结构族总数。
    pub total: usize,
    /// 已完整交付的结构族数。
    pub available: usize,
    /// 部分交付的结构族数。
    pub partial: usize,
    /// 尚在规划的结构族数。
    pub planned: usize,
    /// 仍缺少叶级机器目录的结构族数。
    pub missing_leaf_catalog: usize,
}

/// 按稳定 ID 查询结构族。
pub fn structure_family(id: &str) -> Option<&'static StructureFamilyDescriptor> {
    RCMG_STRUCTURE_CATALOG
        .iter()
        .find(|descriptor| descriptor.id == id)
}

/// 查询唯一所有权 crate 管理的结构族。
pub fn families_owned_by(
    owner_crate: &str,
) -> impl Iterator<Item = &'static StructureFamilyDescriptor> + '_ {
    RCMG_STRUCTURE_CATALOG
        .iter()
        .filter(move |descriptor| descriptor.owner_crate == owner_crate)
}

/// 查询提供指定细粒度能力的全部结构族。
pub fn structure_families_by_capability(
    capability: StructureCapability,
) -> impl Iterator<Item = &'static StructureFamilyDescriptor> {
    RCMG_STRUCTURE_CATALOG
        .iter()
        .filter(move |descriptor| descriptor.supports(capability))
}

/// 按场景能力需求查询候选结构族，调用方无需知道具体树或存储后端。
pub fn structure_families_matching<'a>(
    requirement: StructureRequirement<'a>,
) -> impl Iterator<Item = &'static StructureFamilyDescriptor> + 'a {
    RCMG_STRUCTURE_CATALOG.iter().filter(move |descriptor| {
        requirement
            .domain
            .is_none_or(|domain| descriptor.domain == domain)
            && requirement
                .authority
                .is_none_or(|authority| descriptor.authority == authority)
            && requirement
                .update_model
                .is_none_or(|model| descriptor.update_model == model)
            && maturity_rank(descriptor.maturity) >= maturity_rank(requirement.minimum_maturity)
            && requirement
                .required_capabilities
                .iter()
                .all(|capability| descriptor.supports(*capability))
    })
}

/// 汇总结构族交付状态，避免文档与机器目录分别统计。
pub fn structure_catalog_summary() -> StructureCatalogSummary {
    let mut summary = StructureCatalogSummary {
        total: RCMG_STRUCTURE_CATALOG.len(),
        ..StructureCatalogSummary::default()
    };
    for descriptor in RCMG_STRUCTURE_CATALOG {
        match descriptor.maturity {
            StructureMaturity::Available => summary.available += 1,
            StructureMaturity::Partial => summary.partial += 1,
            StructureMaturity::Planned => summary.planned += 1,
        }
        if descriptor.leaf_catalog_state == LeafCatalogState::Required {
            summary.missing_leaf_catalog += 1;
        }
    }
    summary
}

const fn maturity_rank(maturity: StructureMaturity) -> u8 {
    match maturity {
        StructureMaturity::Planned => 0,
        StructureMaturity::Partial => 1,
        StructureMaturity::Available => 2,
    }
}
