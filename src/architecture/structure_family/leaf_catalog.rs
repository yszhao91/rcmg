//! 所有权 crate 的结构后端目录契约。

use super::{LeafCatalogState, RCMG_STRUCTURE_CATALOG, structure_family};
pub use rcmg_core::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureDimensionality,
};

/// 叶级目录与根目录之间的契约错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeafStructureCatalogIssueKind {
    /// 叶级目录 ID 或 Rust 路径为空。
    EmptyCatalogIdentity,
    /// 所有权 crate 名称不符合约定。
    InvalidOwner,
    /// 叶级目录没有后端条目。
    EmptyCatalog,
    /// 后端 ID、结构族 ID 或显示名称为空。
    EmptyBackendIdentity,
    /// 同一目录内出现重复后端 ID。
    DuplicateBackendId,
    /// 后端引用了未知结构族。
    UnknownFamily,
    /// 后端目录与结构族所有权不一致。
    OwnerMismatch,
    /// 根目录登记的叶级路径与实际目录不一致。
    CatalogPathMismatch,
    /// 根目录尚未登记已经存在的叶级目录。
    RootRegistrationMissing,
    /// 后端没有声明能力。
    MissingCapabilities,
    /// 后端声明了结构族不支持的能力。
    UnsupportedCapability,
    /// 后端能力数量与能力映射不一致。
    MissingMappedCapabilities,
    /// 非规划后端缺少实现类型。
    MissingImplementationType,
    /// 后端实现类型名称无效。
    InvalidImplementationType,
    /// 后端没有专业工作负载标签。
    MissingWorkloadTags,
    /// 根结构族已经指向该目录，但目录没有任何后端或明确规划项。
    MissingFamilyBackend,
}

/// 可由测试、架构门禁、CLI 和 AI 诊断消费的审计结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeafStructureCatalogIssue {
    /// 发生问题的叶级目录稳定 ID。
    pub catalog_id: &'static str,
    /// 发生问题的后端稳定 ID；目录级问题为空。
    pub backend_id: &'static str,
    /// 关联结构族稳定 ID；目录级问题可以为空。
    pub family_id: &'static str,
    /// 问题类别。
    pub kind: LeafStructureCatalogIssueKind,
}

/// 一个叶级目录的交付统计。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LeafStructureCatalogSummary {
    /// 后端总数。
    pub total: usize,
    /// 目录声明为 Available 的后端数；不是正确性、性能或生产验收数量。
    pub available: usize,
    /// 实验后端数。
    pub experimental: usize,
    /// 规划后端数。
    pub planned: usize,
    /// 已绑定真实实现类型的后端数。
    pub implemented: usize,
}

/// 汇总叶级后端状态，不要求调用方了解领域描述符类型。
pub fn summarize_leaf_structure_catalog<B: LeafStructureBackend>(
    backends: &[B],
) -> LeafStructureCatalogSummary {
    let mut summary = LeafStructureCatalogSummary {
        total: backends.len(),
        ..LeafStructureCatalogSummary::default()
    };
    for backend in backends {
        match backend.maturity() {
            LeafBackendMaturity::Available => summary.available += 1,
            LeafBackendMaturity::Experimental => summary.experimental += 1,
            LeafBackendMaturity::Planned => summary.planned += 1,
        }
        if backend.implementation_type().is_some() {
            summary.implemented += 1;
        }
    }
    summary
}

/// 校验叶级目录和唯一根目录之间的所有权及能力契约。
pub fn validate_leaf_structure_catalog<B: LeafStructureBackend>(
    catalog: &LeafStructureCatalog,
    backends: &[B],
) -> Result<(), Vec<LeafStructureCatalogIssue>> {
    let mut issues = Vec::new();
    if catalog.id.is_empty() || catalog.rust_path.is_empty() {
        issues.push(catalog_issue(
            catalog,
            LeafStructureCatalogIssueKind::EmptyCatalogIdentity,
        ));
    }
    if !catalog.owner_crate.starts_with("rcmg-") {
        issues.push(catalog_issue(
            catalog,
            LeafStructureCatalogIssueKind::InvalidOwner,
        ));
    }
    if backends.is_empty() {
        issues.push(catalog_issue(
            catalog,
            LeafStructureCatalogIssueKind::EmptyCatalog,
        ));
    }

    for family in RCMG_STRUCTURE_CATALOG
        .iter()
        .filter(|family| family.leaf_catalog == Some(catalog.rust_path))
    {
        if !backends
            .iter()
            .any(|backend| backend.family_id() == family.id)
        {
            issues.push(family_issue(
                catalog,
                family.id,
                LeafStructureCatalogIssueKind::MissingFamilyBackend,
            ));
        }
    }

    for (index, backend) in backends.iter().enumerate() {
        if backend.id().is_empty()
            || backend.family_id().is_empty()
            || backend.display_name().is_empty()
        {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::EmptyBackendIdentity,
            ));
        }
        if backends[..index]
            .iter()
            .any(|previous| previous.id() == backend.id())
        {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::DuplicateBackendId,
            ));
        }
        let Some(family) = structure_family(backend.family_id()) else {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::UnknownFamily,
            ));
            continue;
        };
        if family.owner_crate != catalog.owner_crate {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::OwnerMismatch,
            ));
        }
        if family.leaf_catalog != Some(catalog.rust_path) {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::CatalogPathMismatch,
            ));
        }
        if family.leaf_catalog_state == LeafCatalogState::Required {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::RootRegistrationMissing,
            ));
        }
        if backend.capability_count() == 0 {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::MissingCapabilities,
            ));
        }
        if (0..backend.capability_count())
            .filter_map(|index| backend.capability(index))
            .any(|capability| !family.supports(capability))
        {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::UnsupportedCapability,
            ));
        }
        if backend.capability_count() > 0
            && !(0..backend.capability_count()).any(|index| backend.capability(index).is_some())
        {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::MissingMappedCapabilities,
            ));
        }
        if backend.maturity() != LeafBackendMaturity::Planned
            && backend.implementation_type().is_none()
        {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::MissingImplementationType,
            ));
        }
        if backend.implementation_type().is_some_and(str::is_empty) {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::InvalidImplementationType,
            ));
        }
        if backend.workload_tags().is_empty() {
            issues.push(backend_issue(
                catalog,
                backend,
                LeafStructureCatalogIssueKind::MissingWorkloadTags,
            ));
        }
    }

    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}

const fn catalog_issue(
    catalog: &LeafStructureCatalog,
    kind: LeafStructureCatalogIssueKind,
) -> LeafStructureCatalogIssue {
    LeafStructureCatalogIssue {
        catalog_id: catalog.id,
        backend_id: "",
        family_id: "",
        kind,
    }
}

const fn family_issue(
    catalog: &LeafStructureCatalog,
    family_id: &'static str,
    kind: LeafStructureCatalogIssueKind,
) -> LeafStructureCatalogIssue {
    LeafStructureCatalogIssue {
        catalog_id: catalog.id,
        backend_id: "",
        family_id,
        kind,
    }
}

fn backend_issue<B: LeafStructureBackend>(
    catalog: &LeafStructureCatalog,
    backend: &B,
    kind: LeafStructureCatalogIssueKind,
) -> LeafStructureCatalogIssue {
    LeafStructureCatalogIssue {
        catalog_id: catalog.id,
        backend_id: backend.id(),
        family_id: backend.family_id(),
        kind,
    }
}
