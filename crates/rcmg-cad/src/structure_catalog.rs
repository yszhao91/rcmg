//! CAD 领域权威结构的唯一叶级目录。

use rcmg_core::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-cad` 唯一结构目录身份。
pub const CAD_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-cad.structures",
    owner_crate: "rcmg-cad",
    rust_path: "rcmg_cad::structure_catalog",
};

/// 一个 CAD 权威结构后端的机器可读描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CadStructureDescriptor {
    /// 稳定后端标识。
    pub id: &'static str,
    /// 根结构族标识。
    pub family_id: &'static str,
    /// 用户可读名称。
    pub display_name: &'static str,
    /// 实际交付成熟度。
    pub maturity: LeafBackendMaturity,
    /// 已实现类型；规划项为 `None`。
    pub implementation_type: Option<&'static str>,
    /// 主要更新模型。
    pub update_model: StructureUpdateModel,
    /// 通用能力端口。
    pub capabilities: &'static [StructureCapability],
    /// 适用范围和限制。
    pub workload_tags: &'static str,
}

impl LeafStructureBackend for CadStructureDescriptor {
    fn id(&self) -> &'static str {
        self.id
    }
    fn family_id(&self) -> &'static str {
        self.family_id
    }
    fn display_name(&self) -> &'static str {
        self.display_name
    }
    fn maturity(&self) -> LeafBackendMaturity {
        self.maturity
    }
    fn implementation_type(&self) -> Option<&'static str> {
        self.implementation_type
    }
    fn update_model(&self) -> StructureUpdateModel {
        self.update_model
    }
    fn dimensionality(&self) -> StructureDimensionality {
        StructureDimensionality::Three
    }
    fn capability_count(&self) -> usize {
        self.capabilities.len()
    }
    fn capability(&self, index: usize) -> Option<StructureCapability> {
        self.capabilities.get(index).copied()
    }
    fn workload_tags(&self) -> &'static str {
        self.workload_tags
    }
}

const fn d(
    id: &'static str,
    display_name: &'static str,
    maturity: LeafBackendMaturity,
    implementation_type: Option<&'static str>,
    update_model: StructureUpdateModel,
    capabilities: &'static [StructureCapability],
    workload_tags: &'static str,
) -> CadStructureDescriptor {
    CadStructureDescriptor {
        id,
        family_id: "assembly.occurrence_graph",
        display_name,
        maturity,
        implementation_type,
        update_model,
        capabilities,
        workload_tags,
    }
}

/// 当前装配结构与完整 occurrence DAG 的明确交付差距。
pub const CAD_STRUCTURE_CATALOG: &[CadStructureDescriptor] = &[
    d(
        "assembly.tree_occurrence",
        "装配层级树与节点索引",
        LeafBackendMaturity::Experimental,
        Some("rcmg_cad::AssemblyTree"),
        StructureUpdateModel::Transactional,
        &[
            StructureCapability::DependencyOrdering,
            StructureCapability::StableIdentity,
        ],
        "occurrence DAG 的兼容展开视图、深广遍历和世界变换；不是共享定义的可写事实来源",
    ),
    d(
        "assembly.document_aggregate",
        "装配文档聚合根",
        LeafBackendMaturity::Experimental,
        Some("rcmg_cad::Assembly"),
        StructureUpdateModel::Transactional,
        &[
            StructureCapability::DependencyOrdering,
            StructureCapability::StableIdentity,
        ],
        "零件定义、组件实例、配合、配置、特征和装配序列的一致性边界",
    ),
    d(
        "assembly.bom_occurrence_set",
        "BOM occurrence 派生集合",
        LeafBackendMaturity::Experimental,
        Some("rcmg_cad::BOMOccurrenceSet"),
        StructureUpdateModel::ImmutableBuild,
        &[
            StructureCapability::DependencyOrdering,
            StructureCapability::StableIdentity,
        ],
        "结构化、仅零件和扁平 BOM；必须从权威 occurrence 图派生而非反向修改",
    ),
    d(
        "assembly.occurrence_dag",
        "共享定义装配 occurrence DAG",
        LeafBackendMaturity::Experimental,
        Some("rcmg_cad::AssemblyOccurrenceDag"),
        StructureUpdateModel::Transactional,
        &[
            StructureCapability::DependencyOrdering,
            StructureCapability::StableIdentity,
        ],
        "ComponentId 实例身份、PartId/AssemblyId 共享定义、环检测、事务、验证和树兼容投影",
    ),
    d(
        "assembly.versioned_occurrence_dag",
        "版本化装配 occurrence DAG",
        LeafBackendMaturity::Experimental,
        Some("rcmg_cad::assembly::occurrence::versioned::VersionedOccurrenceDocument"),
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::DependencyOrdering,
            StructureCapability::StableIdentity,
            StructureCapability::VersionedAccess,
        ],
        "共享定义、实例状态、配置分支、变化清单、不可变快照、求值缓存晋升、合并父和乐观并发提交；包围传播与局部加载由派生层负责",
    ),
];
