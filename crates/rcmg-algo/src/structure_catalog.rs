//! 高级几何算法拥有的结构目录。

use rcmg_core::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-algo` 唯一结构目录身份。
pub const ALGORITHM_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-algo.structures",
    owner_crate: "rcmg-algo",
    rust_path: "rcmg_algo::structure_catalog",
};

/// 邻近剖分结构的机器可读描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlgorithmStructureDescriptor {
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

impl LeafStructureBackend for AlgorithmStructureDescriptor {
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

/// 邻近剖分结构尚未被现有网格三角化或 BSP 实现替代。
pub const ALGORITHM_STRUCTURE_CATALOG: &[AlgorithmStructureDescriptor] =
    &[AlgorithmStructureDescriptor {
        id: "proximity.certified_delaunay",
        family_id: "geometry.proximity_subdivision",
        display_name: "认证 Delaunay/Voronoi 剖分",
        maturity: LeafBackendMaturity::Planned,
        implementation_type: None,
        update_model: StructureUpdateModel::Transactional,
        capabilities: &[
            StructureCapability::Nearest,
            StructureCapability::PointLocation,
            StructureCapability::TopologyIncidence,
            StructureCapability::StableIdentity,
        ],
        workload_tags: "Delaunay、受限 Delaunay、Voronoi、中轴和最近特征图",
    }];
