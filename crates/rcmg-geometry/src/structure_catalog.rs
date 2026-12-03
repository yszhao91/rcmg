//! 基础几何拥有的结构目录。

use rcmg_core::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-geometry` 唯一结构目录身份。
pub const GEOMETRY_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-geometry.structures",
    owner_crate: "rcmg-geometry",
    rust_path: "rcmg_geometry::structure_catalog",
};

/// 一个基础几何结构后端的机器可读描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeometryStructureDescriptor {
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

impl LeafStructureBackend for GeometryStructureDescriptor {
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

/// 隐式体结构尚未由普通 AABB、网格或解析图元冒充实现。
pub const GEOMETRY_STRUCTURE_CATALOG: &[GeometryStructureDescriptor] =
    &[GeometryStructureDescriptor {
        id: "geometry.sparse_implicit_volume",
        family_id: "geometry.implicit_volume",
        display_name: "稀疏隐式材料体场",
        maturity: LeafBackendMaturity::Planned,
        implementation_type: None,
        update_model: StructureUpdateModel::Incremental,
        capabilities: &[
            StructureCapability::BoundsRange,
            StructureCapability::Nearest,
            StructureCapability::PointLocation,
            StructureCapability::OutOfCoreAccess,
            StructureCapability::ErrorBoundPropagation,
        ],
        workload_tags: "窄带 SDF、材料场、扫描重建、晶格、拓扑优化和混合建模",
    }];
