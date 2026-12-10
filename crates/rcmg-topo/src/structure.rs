//! 拓扑结构后端的唯一叶级目录。

use rcmg_core::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-topo` 唯一结构目录身份。
pub const TOPOLOGY_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-topo.structures",
    owner_crate: "rcmg-topo",
    rust_path: "rcmg_topo::structure",
};

/// 一个拓扑结构后端的机器可读描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopologyStructureDescriptor {
    /// 跨版本稳定的后端标识。
    pub id: &'static str,
    /// 根结构目录中的稳定族标识。
    pub family_id: &'static str,
    /// 面向用户和诊断的名称。
    pub display_name: &'static str,
    /// 当前实际交付成熟度。
    pub maturity: LeafBackendMaturity,
    /// 已实现后端的公开类型；规划项为 `None`。
    pub implementation_type: Option<&'static str>,
    /// 结构的主要更新语义。
    pub update_model: StructureUpdateModel,
    /// 结构原生支持的维度。
    pub dimensionality: StructureDimensionality,
    /// 已暴露的通用能力端口。
    pub capabilities: &'static [StructureCapability],
    /// 典型工作负载和使用限制。
    pub workload_tags: &'static str,
}

impl LeafStructureBackend for TopologyStructureDescriptor {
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

macro_rules! descriptor {
    (
        $id:expr,
        $family_id:expr,
        $display_name:expr,
        $maturity:expr,
        $implementation_type:expr,
        $update_model:expr,
        $dimensionality:expr,
        $capabilities:expr,
        $workload_tags:expr $(,)?
    ) => {
        TopologyStructureDescriptor {
            id: $id,
            family_id: $family_id,
            display_name: $display_name,
            maturity: $maturity,
            implementation_type: $implementation_type,
            update_model: $update_model,
            dimensionality: $dimensionality,
            capabilities: $capabilities,
            workload_tags: $workload_tags,
        }
    };
}

/// 已交付结构与专业 CAD 必需规划结构的单一目录。
pub const TOPOLOGY_STRUCTURE_CATALOG: &[TopologyStructureDescriptor] = &[
    descriptor!(
        "topology.derived_brep",
        "topology.brep_adjacency",
        "派生直边环图与有界原子Euler编辑",
        LeafBackendMaturity::Experimental,
        Some("rcmg_topo::BRep"),
        StructureUpdateModel::Transactional,
        StructureDimensionality::Three,
        &[StructureCapability::TopologyIncidence],
        "m坐标、无向边邻接、简单外环/孔环、真实增删拆并与完整稠密重映射；非稳定作者ID，不授予精确曲面/材料域或顶点流形扇证书；单快照预算，原子草稿O(N)存储",
    ),
    descriptor!(
        "topology.planar_arrangement",
        "topology.planar_subdivision",
        "增量平面排列与半边环",
        LeafBackendMaturity::Experimental,
        Some("rcmg_topo::planar_arrangement::PlanarArrangement"),
        StructureUpdateModel::Transactional,
        StructureDimensionality::Two,
        &[
            StructureCapability::TopologyIncidence,
            StructureCapability::PointLocation,
            StructureCapability::StableIdentity,
        ],
        "草图区域、孔洞、自交诊断、轮廓修复；稳健谓词和完整点定位仍需加强",
    ),
    descriptor!(
        "topology.exact_brep_adjacency",
        "topology.brep_adjacency",
        "精确 B-Rep 邻接",
        LeafBackendMaturity::Experimental,
        Some("rcmg_topo::BRepTopology"),
        StructureUpdateModel::Transactional,
        StructureDimensionality::Three,
        &[
            StructureCapability::TopologyIncidence,
            StructureCapability::StableIdentity,
        ],
        "顶点、边、环、面、壳关联、p-curve、顶点扇/壳体流形/方向/Euler 属验证、原子事务和类型化命令；持久命名仍由 CAD provenance 层补齐",
    ),
    descriptor!(
        "topology.manifold_halfedge",
        "topology.manifold_surface",
        "通用流形曲面拓扑",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Transactional,
        StructureDimensionality::Three,
        &[
            StructureCapability::TopologyIncidence,
            StructureCapability::StableIdentity,
        ],
        "通用曲面 half-edge、winged-edge 和 quad-edge；不以 B-Rep 专用类型冒充",
    ),
    descriptor!(
        "topology.radial_edge",
        "topology.nonmanifold_cell",
        "非流形 radial-edge 邻接",
        LeafBackendMaturity::Experimental,
        Some("radial_edge"),
        StructureUpdateModel::Transactional,
        StructureDimensionality::Three,
        &[
            StructureCapability::TopologyIncidence,
            StructureCapability::StableIdentity,
        ],
        "任意径向面数、面环与径向双循环、稳定 ID 和结构验证",
    ),
    descriptor!(
        "topology.generalized_cell_complex",
        "topology.nonmanifold_cell",
        "广义胞腔复形",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Transactional,
        StructureDimensionality::Arbitrary,
        &[
            StructureCapability::TopologyIncidence,
            StructureCapability::StableIdentity,
        ],
        "cell-tuple、combinatorial map、generalized map 和混合维实体",
    ),
    descriptor!(
        "topology.geometry_canonicalization",
        "topology.geometry_canonicalization",
        "容差几何规范化索引",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Incremental,
        StructureDimensionality::Three,
        &[
            StructureCapability::BoundsRange,
            StructureCapability::TopologyIncidence,
            StructureCapability::DynamicConnectivity,
            StructureCapability::StableIdentity,
        ],
        "缝合、去重、导入修复、容差桶、几何签名和双向关联",
    ),
    descriptor!(
        "topology.regularized_boolean_set",
        "topology.boolean_set",
        "正则布尔集合与胞腔分类",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Transactional,
        StructureDimensionality::Three,
        &[
            StructureCapability::PointLocation,
            StructureCapability::TopologyIncidence,
            StructureCapability::StableIdentity,
            StructureCapability::ExactConstruction,
        ],
        "CSG DAG、Nef 集合、BSP solid、winding 分类和非流形布尔",
    ),
];
