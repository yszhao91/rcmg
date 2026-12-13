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
    /// 真实几何维数范围，不从结构族名称推断。
    pub dimensionality: StructureDimensionality,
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
        self.dimensionality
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

/// 点集DT以有限独立条目登记；规划中的认证/3D/中轴不被它或CDT冒充。
pub const ALGORITHM_STRUCTURE_CATALOG: &[AlgorithmStructureDescriptor] = &[
    AlgorithmStructureDescriptor {
        id: "proximity.certified_delaunay",
        family_id: "geometry.proximity_subdivision",
        display_name: "认证 Delaunay/Voronoi 剖分",
        maturity: LeafBackendMaturity::Planned,
        implementation_type: None,
        update_model: StructureUpdateModel::Transactional,
        dimensionality: StructureDimensionality::Arbitrary,
        capabilities: &[
            StructureCapability::Nearest,
            StructureCapability::PointLocation,
            StructureCapability::TopologyIncidence,
            StructureCapability::StableIdentity,
        ],
        workload_tags: "Delaunay、受限 Delaunay、Voronoi、中轴和最近特征图",
    },
    AlgorithmStructureDescriptor {
        id: "proximity.delaunay2_f64",
        family_id: "geometry.proximity_subdivision",
        display_name: "原生f64二维点集Delaunay",
        maturity: LeafBackendMaturity::Experimental,
        implementation_type: Some("rcmg_algo::delaunay2::Delaunay2"),
        update_model: StructureUpdateModel::Transactional,
        dimensionality: StructureDimensionality::Two,
        capabilities: &[
            StructureCapability::Nearest,
            StructureCapability::PointLocation,
            StructureCapability::TopologyIncidence,
            StructureCapability::StableIdentity,
        ],
        workload_tags: "普通欧氏2D点集；原u64身份/cohort、低维、邻接、编辑/重建及同源Voronoi。对偶保射线/整线/共圆零长；有限凹/孔域裁剪复用Topo，坐标估计附包围并核显式容差。不是CDT、3D或精确代数坐标。",
    },
];
