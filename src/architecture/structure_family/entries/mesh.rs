//! 原结构族的职责分组；成熟度与叶级目录合同保持原记录。
use super::*;

pub(super) const MESH_CONNECTIVITY: F = f!(
    "mesh.connectivity",
    "网格关联结构",
    D::MeshConnectivity,
    "rcmg-mesh",
    A::Authoritative,
    U::Transactional,
    M::Partial,
    MESH_CATALOG,
    Registered,
    &[C::TopologyIncidence, C::DynamicConnectivity],
    &[
        "Vertex-Face Adjacency",
        "Edge-Face Adjacency",
        "CSR Mesh Graph",
        "Boundary Loop Table",
    ],
    "网格编辑、边界提取、质量诊断",
);

pub(super) const MESH_SUBDIVISION_STENCIL: F = f!(
    "mesh.subdivision_stencil",
    "网格细分模板",
    D::MeshConnectivity,
    "rcmg-mesh",
    A::Derived,
    U::Versioned,
    M::Partial,
    MESH_CATALOG,
    Registered,
    &[C::TopologyIncidence, C::SparseLinearOperator],
    &[
        "Subdivision Stencil",
        "Patch Table",
        "Limit Surface Table",
        "Crease Graph",
    ],
    "曲面细分、多分辨率显示、极限曲面",
);

pub(super) const MESH_MULTIRESOLUTION: F = f!(
    "mesh.multiresolution",
    "多分辨率几何结构",
    D::MultiResolution,
    "rcmg-mesh",
    A::Derived,
    U::Versioned,
    M::Planned,
    MESH_CATALOG,
    Registered,
    &[
        C::BoundsRange,
        C::TopologyIncidence,
        C::VersionedAccess,
        C::OutOfCoreAccess,
    ],
    &[
        "Progressive Mesh",
        "Subdivision Hierarchy",
        "Meshlet",
        "Error Tree",
        "LOD DAG",
    ],
    "大模型显示、层次拾取、曲面细分、流式传输",
);
