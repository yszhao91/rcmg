//! 稀疏数值结构的唯一叶级目录。

use rcmg_core::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-linalg` 唯一结构目录身份。
pub const LINALG_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-linalg.structures",
    owner_crate: "rcmg-linalg",
    rust_path: "rcmg_linalg::structure_catalog",
};

/// 一个稀疏数值结构后端的机器可读描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinearAlgebraStructureDescriptor {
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
    /// 典型工作负载和限制。
    pub workload_tags: &'static str,
}

impl LeafStructureBackend for LinearAlgebraStructureDescriptor {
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
        self.workload_tags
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
        $workload_tags:expr $(,)?
    ) => {
        LinearAlgebraStructureDescriptor {
            id: $id,
            family_id: $family_id,
            display_name: $display_name,
            maturity: $maturity,
            implementation_type: $implementation_type,
            update_model: $update_model,
            capabilities: $capabilities,
            workload_tags: $workload_tags,
        }
    };
}

const SPARSE: &[StructureCapability] = &[
    StructureCapability::SparseLinearOperator,
    StructureCapability::BlockPartition,
];

/// 已交付稀疏存储、符号分析和块方程结构。
pub const LINALG_STRUCTURE_CATALOG: &[LinearAlgebraStructureDescriptor] = &[
    descriptor!(
        "numeric.coo",
        "numeric.sparse_matrix",
        "COO 装配矩阵",
        LeafBackendMaturity::Available,
        Some("rcmg_linalg::CooMatrix"),
        StructureUpdateModel::Transactional,
        SPARSE,
        "增量装配、重复项归并和 CSR/CSC 构建输入",
    ),
    descriptor!(
        "numeric.csr",
        "numeric.sparse_matrix",
        "CSR 行压缩矩阵",
        LeafBackendMaturity::Available,
        Some("rcmg_linalg::CsrMatrix"),
        StructureUpdateModel::ImmutableBuild,
        SPARSE,
        "稀疏算子、迭代法、正规方程和行访问",
    ),
    descriptor!(
        "numeric.csc",
        "numeric.sparse_matrix",
        "CSC 列压缩矩阵",
        LeafBackendMaturity::Available,
        Some("rcmg_linalg::CscMatrix"),
        StructureUpdateModel::ImmutableBuild,
        SPARSE,
        "列访问、转置操作和直接分解输入",
    ),
    descriptor!(
        "numeric.block_csr",
        "numeric.block_system",
        "固定块 CSR",
        LeafBackendMaturity::Available,
        Some("rcmg_linalg::BlockCsrMatrix"),
        StructureUpdateModel::Transactional,
        &[
            StructureCapability::SparseLinearOperator,
            StructureCapability::BlockPartition,
        ],
        "固定自由度块、几何约束和多体方程",
    ),
    descriptor!(
        "numeric.variable_block_csr",
        "numeric.block_system",
        "变量块 CSR",
        LeafBackendMaturity::Available,
        Some("rcmg_linalg::VariableBlockCsrMatrix"),
        StructureUpdateModel::Transactional,
        &[
            StructureCapability::SparseLinearOperator,
            StructureCapability::BlockPartition,
        ],
        "异构图元自由度、装配组件块和 Schur 消元",
    ),
    descriptor!(
        "numeric.variable_block_elimination",
        "numeric.block_system",
        "变量块消元计划",
        LeafBackendMaturity::Experimental,
        Some("rcmg_linalg::VariableBlockEliminationPlan"),
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::SparseLinearOperator,
            StructureCapability::BlockPartition,
            StructureCapability::SymbolicFactorization,
        ],
        "重复约束求解、变量块 Schur 和消元顺序复用",
    ),
    descriptor!(
        "numeric.symbolic_symmetric",
        "numeric.symbolic_factorization",
        "稀疏对称符号分析",
        LeafBackendMaturity::Experimental,
        Some("rcmg_linalg::SparseSymbolicAnalysis"),
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::SymbolicFactorization,
            StructureCapability::DependencyOrdering,
        ],
        "最小度排序、消元结构和重复 LDLT 分解准备",
    ),
];
