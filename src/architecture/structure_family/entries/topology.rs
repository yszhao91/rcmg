//! 原结构族的职责分组；成熟度与叶级目录合同保持原记录。
use super::*;

pub(super) const TOPOLOGY_PLANAR_SUBDIVISION: F = f!(
    "topology.planar_subdivision",
    "平面 subdivision 拓扑",
    D::Topology,
    "rcmg-topo",
    A::Workspace,
    U::Transactional,
    M::Partial,
    TOPOLOGY_CATALOG,
    Registered,
    &[C::TopologyIncidence, C::PointLocation, C::StableIdentity],
    &[
        "DCEL",
        "Arrangement Graph",
        "Face Cycle Table",
        "Trapezoidal Adjacency",
    ],
    "平面排列、轮廓修复、截面布尔",
);

pub(super) const TOPOLOGY_MANIFOLD_SURFACE: F = f!(
    "topology.manifold_surface",
    "流形曲面拓扑",
    D::Topology,
    "rcmg-topo",
    A::Authoritative,
    U::Transactional,
    M::Planned,
    TOPOLOGY_CATALOG,
    Registered,
    &[C::TopologyIncidence, C::StableIdentity],
    &["Half-Edge", "Winged-Edge", "Quad-Edge", "Corner Table"],
    "流形网格、局部编辑、邻接遍历",
);

pub(super) const TOPOLOGY_NONMANIFOLD_CELL: F = f!(
    "topology.nonmanifold_cell",
    "非流形与胞腔拓扑",
    D::Topology,
    "rcmg-topo",
    A::Authoritative,
    U::Transactional,
    M::Planned,
    TOPOLOGY_CATALOG,
    Registered,
    &[C::TopologyIncidence, C::StableIdentity],
    &[
        "Radial-Edge",
        "Cell-Tuple",
        "Generalized Map",
        "Incidence Complex",
    ],
    "非流形布尔、混合维实体、拓扑修复",
);

pub(super) const TOPOLOGY_BREP_ADJACENCY: F = f!(
    "topology.brep_adjacency",
    "B-Rep 邻接与命名",
    D::Topology,
    "rcmg-topo",
    A::Authoritative,
    U::Versioned,
    M::Partial,
    TOPOLOGY_CATALOG,
    Registered,
    &[C::TopologyIncidence, C::StableIdentity, C::VersionedAccess],
    &[
        "B-Rep Adjacency",
        "Euler Operator Tables",
        "Persistent Naming Map",
        "Provenance Graph",
    ],
    "实体布尔、持久命名、特征重建、修复",
);

pub(super) const TOPOLOGY_GEOMETRY_CANONICALIZATION: F = f!(
    "topology.geometry_canonicalization",
    "几何规范化索引",
    D::Topology,
    "rcmg-topo",
    A::Workspace,
    U::Incremental,
    M::Planned,
    TOPOLOGY_CATALOG,
    Registered,
    &[
        C::BoundsRange,
        C::TopologyIncidence,
        C::DynamicConnectivity,
        C::StableIdentity,
    ],
    &[
        "Tolerance Bucket",
        "Quantized Hash",
        "Geometry Signature",
        "Union-Find",
        "Bidirectional Association",
    ],
    "缝合、去重、拓扑修复、交换格式导入",
);

pub(super) const TOPOLOGY_BOOLEAN_SET: F = f!(
    "topology.boolean_set",
    "正则布尔集合表示",
    D::BooleanSet,
    "rcmg-topo",
    A::Authoritative,
    U::Transactional,
    M::Planned,
    TOPOLOGY_CATALOG,
    Registered,
    &[
        C::PointLocation,
        C::TopologyIncidence,
        C::StableIdentity,
        C::ExactConstruction,
    ],
    &[
        "CSG DAG",
        "Nef Set",
        "BSP Solid",
        "Cell Complex",
        "Winding Classification",
    ],
    "正则布尔、非流形布尔、分割、精确内外判定",
);

pub(super) const GEOMETRY_IMPLICIT_VOLUME: F = f!(
    "geometry.implicit_volume",
    "隐式体场结构",
    D::VolumetricField,
    "rcmg-geometry",
    A::Derived,
    U::Incremental,
    M::Planned,
    GEOMETRY_CATALOG,
    Registered,
    &[
        C::BoundsRange,
        C::Nearest,
        C::PointLocation,
        C::OutOfCoreAccess,
        C::ErrorBoundPropagation,
    ],
    &[
        "Sparse Voxel",
        "SVO",
        "Voxel DAG",
        "Narrow-Band SDF",
        "Material Field",
    ],
    "扫描重建、晶格、拓扑优化、混合建模、碰撞距离场",
);
