//! 认证数值表示的唯一叶级目录。

use rcmg_traits::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-scalar` 唯一结构目录身份。
pub const SCALAR_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-scalar.structures",
    owner_crate: "rcmg-scalar",
    rust_path: "rcmg_scalar::structure_catalog",
};

/// 一个认证数值表示后端的机器可读描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScalarStructureDescriptor {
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
    /// 通用能力端口。
    pub capabilities: &'static [StructureCapability],
    /// 适用范围和限制。
    pub workload_tags: &'static str,
}

impl LeafStructureBackend for ScalarStructureDescriptor {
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
        StructureUpdateModel::ImmutableBuild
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

const fn d(
    id: &'static str,
    display_name: &'static str,
    maturity: LeafBackendMaturity,
    implementation_type: Option<&'static str>,
    capabilities: &'static [StructureCapability],
    workload_tags: &'static str,
) -> ScalarStructureDescriptor {
    ScalarStructureDescriptor {
        id,
        family_id: "numeric.certified_representation",
        display_name,
        maturity,
        implementation_type,
        capabilities,
        workload_tags,
    }
}

/// 已交付认证表示和必须显式追踪的精确数值规划项。
pub const SCALAR_STRUCTURE_CATALOG: &[ScalarStructureDescriptor] = &[
    d(
        "numeric.interval64",
        "向外舍入 f64 区间",
        LeafBackendMaturity::Available,
        Some("rcmg_scalar::Interval64"),
        &[StructureCapability::ErrorBoundPropagation],
        "基本四则、平方、交并和误差包络；超越函数区间扩展尚未交付",
    ),
    d(
        "numeric.expansion64",
        "浮点展开式",
        LeafBackendMaturity::Experimental,
        Some("rcmg_scalar::Expansion64"),
        &[
            StructureCapability::CertifiedPredicate,
            StructureCapability::ExactConstruction,
        ],
        "有限 f64 的加减乘和小型行列式；非有限输入与溢出策略仍需完善",
    ),
    d(
        "numeric.big_rational",
        "任意精度有理数",
        LeafBackendMaturity::Planned,
        None,
        &[
            StructureCapability::CertifiedPredicate,
            StructureCapability::ExactConstruction,
        ],
        "精确构造、布尔交点和交换格式有理参数",
    ),
    d(
        "numeric.algebraic_real",
        "实代数数",
        LeafBackendMaturity::Planned,
        None,
        &[
            StructureCapability::CertifiedPredicate,
            StructureCapability::ExactConstruction,
        ],
        "多项式根、圆锥曲线交点和精确排序",
    ),
    d(
        "numeric.lazy_exact",
        "惰性精确数值 DAG",
        LeafBackendMaturity::Planned,
        None,
        &[
            StructureCapability::CertifiedPredicate,
            StructureCapability::ExactConstruction,
            StructureCapability::ErrorBoundPropagation,
        ],
        "过滤计算、区间快速路径和按需精确回退",
    ),
];
