//! 网格结构后端的唯一叶级目录。

use rcmg_core::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-mesh` 唯一结构目录身份。
pub const MESH_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-mesh.structures",
    owner_crate: "rcmg-mesh",
    rust_path: "rcmg_mesh::structure",
};

/// 一个网格结构后端的机器可读描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshStructureDescriptor {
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
    /// 已暴露的通用能力端口。
    pub capabilities: &'static [StructureCapability],
    /// 典型工作负载和使用限制。
    pub workload_tags: &'static str,
}

impl LeafStructureBackend for MeshStructureDescriptor {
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
        MeshStructureDescriptor {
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

/// 已交付结构与专业网格处理必需规划结构的单一目录。
pub const MESH_STRUCTURE_CATALOG: &[MeshStructureDescriptor] = &[
    descriptor!(
        "mesh.halfedge_connectivity",
        "mesh.connectivity",
        "可编辑半边网格",
        LeafBackendMaturity::Experimental,
        Some("rcmg_mesh::HalfedgeMesh"),
        StructureUpdateModel::Transactional,
        &[
            StructureCapability::TopologyIncidence,
            StructureCapability::DynamicConnectivity,
        ],
        "局部网格编辑、邻域遍历、边界和流形诊断；非流形径向关联尚未交付",
    ),
    descriptor!(
        "mesh.subdivision_halfedge",
        "mesh.subdivision_stencil",
        "细分曲面半边邻接",
        LeafBackendMaturity::Experimental,
        Some("rcmg_mesh::subdivision::HalfEdgeMesh"),
        StructureUpdateModel::ImmutableBuild,
        &[StructureCapability::TopologyIncidence],
        "Loop 与 Catmull-Clark 细分；显式 patch table、crease graph 和极限模板仍待实现",
    ),
    descriptor!(
        "mesh.progressive_multiresolution",
        "mesh.multiresolution",
        "渐进网格与多分辨率层次",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::BoundsRange,
            StructureCapability::TopologyIncidence,
            StructureCapability::VersionedAccess,
            StructureCapability::OutOfCoreAccess,
        ],
        "Progressive Mesh、meshlet、误差树、LOD DAG 和外存流式传输",
    ),
];
