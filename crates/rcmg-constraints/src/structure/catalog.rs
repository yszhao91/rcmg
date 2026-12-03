//! 约束结构后端的唯一叶级目录。

use rcmg_core::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-constraints` 唯一结构目录身份。
pub const CONSTRAINT_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-constraints.structures",
    owner_crate: "rcmg-constraints",
    rust_path: "rcmg_constraints::structure",
};

/// 一个约束结构后端的机器可读描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintStructureDescriptor {
    pub id: &'static str,
    pub family_id: &'static str,
    pub display_name: &'static str,
    pub maturity: LeafBackendMaturity,
    pub implementation_type: Option<&'static str>,
    pub update_model: StructureUpdateModel,
    pub capabilities: &'static [StructureCapability],
    pub cad_workloads: &'static str,
}

impl LeafStructureBackend for ConstraintStructureDescriptor {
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
        StructureDimensionality::Arbitrary
    }
    fn capability_count(&self) -> usize {
        self.capabilities.len()
    }
    fn capability(&self, index: usize) -> Option<StructureCapability> {
        self.capabilities.get(index).copied()
    }
    fn workload_tags(&self) -> &'static str {
        self.cad_workloads
    }
}

macro_rules! descriptor {
    (
        $id:expr,
        $family_id:expr,
        $display_name:expr,
        $maturity:expr,
        $implementation_type:expr,
        $update_model:expr,
        $capabilities:expr,
        $cad_workloads:expr $(,)?
    ) => {
        ConstraintStructureDescriptor {
            id: $id,
            family_id: $family_id,
            display_name: $display_name,
            maturity: $maturity,
            implementation_type: $implementation_type,
            update_model: $update_model,
            capabilities: $capabilities,
            cad_workloads: $cad_workloads,
        }
    };
}

/// 已交付结构和明确规划后端的单一目录。
pub const CONSTRAINT_STRUCTURE_CATALOG: &[ConstraintStructureDescriptor] = &[
    descriptor!(
        "constraint.incidence_graph",
        "constraint.bipartite_graph",
        "变量-约束增量二部图",
        LeafBackendMaturity::Available,
        Some("rcmg_constraints::ConstraintIncidenceGraph"),
        StructureUpdateModel::Incremental,
        &[
            StructureCapability::DynamicConnectivity,
            StructureCapability::DependencyOrdering,
            StructureCapability::StableIdentity,
        ],
        "区域约束、局部重求解、自由度和影响范围分析",
    ),
    descriptor!(
        "constraint.grouped_rank",
        "constraint.decomposition",
        "分组 Jacobian 秩贡献",
        LeafBackendMaturity::Experimental,
        Some("rcmg_constraints::analyze_grouped_constraint_rank"),
        StructureUpdateModel::Transactional,
        &[
            StructureCapability::DependencyOrdering,
            StructureCapability::BlockPartition,
        ],
        "冗余约束、过约束诊断、约束组贡献分析",
    ),
    descriptor!(
        "constraint.sparse_jacobian_pattern",
        "constraint.jacobian_pattern",
        "稀疏 Jacobian 模式",
        LeafBackendMaturity::Available,
        Some("rcmg_constraints::SparseJacobianPattern"),
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::SparseLinearOperator,
            StructureCapability::SymbolicFactorization,
            StructureCapability::BlockPartition,
        ],
        "Dog-Leg、Newton、LM 的增量稀疏求解",
    ),
    descriptor!(
        "constraint.dm_decomposition",
        "constraint.decomposition",
        "Dulmage-Mendelsohn 分解",
        LeafBackendMaturity::Available,
        Some("rcmg_constraints::decompose_incidence_graph"),
        StructureUpdateModel::Incremental,
        &[
            StructureCapability::DynamicConnectivity,
            StructureCapability::DependencyOrdering,
            StructureCapability::BlockPartition,
        ],
        "欠约束、良定、过约束子系统分区",
    ),
    descriptor!(
        "constraint.kinematic_graph",
        "constraint.kinematic_graph",
        "机构闭环与传动图",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Kinetic,
        &[
            StructureCapability::DynamicConnectivity,
            StructureCapability::DependencyOrdering,
            StructureCapability::TimeWindow,
            StructureCapability::KinematicPropagation,
            StructureCapability::StableIdentity,
        ],
        "配合、齿轮、链条、皮带、凸轮和闭环机构",
    ),
];
