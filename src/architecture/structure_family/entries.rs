//! RCMG 必须覆盖的基础结构族。

use super::types::{
    LeafCatalogState::{Partial, Registered},
    StructureAuthority as A, StructureCapability as C, StructureDomain as D,
    StructureFamilyDescriptor as F, StructureMaturity as M, StructureUpdateModel as U,
};

const SPATIAL_CATALOG: Option<&str> = Some("rcmg_spatial::policy::catalog");
const CONSTRAINT_CATALOG: Option<&str> = Some("rcmg_constraints::structure");
const TOPOLOGY_CATALOG: Option<&str> = Some("rcmg_topo::structure");
const MESH_CATALOG: Option<&str> = Some("rcmg_mesh::structure");
const CORE_CATALOG: Option<&str> = Some("rcmg_core::structure_catalog");
const LINALG_CATALOG: Option<&str> = Some("rcmg_linalg::structure_catalog");
const ALGORITHM_CATALOG: Option<&str> = Some("rcmg_algo::structure_catalog");
const SCALAR_CATALOG: Option<&str> = Some("rcmg_scalar::structure_catalog");
const GEOMETRY_CATALOG: Option<&str> = Some("rcmg_geometry::structure_catalog");
const CAD_CATALOG: Option<&str> = Some("rcmg_cad::structure_catalog");

/// 将结构族目录 DSL 展开为具名描述符，避免暴露易错位的高参数函数接口。
macro_rules! f {
    (
        $id:expr,
        $display_name:expr,
        $domain:expr,
        $owner_crate:expr,
        $authority:expr,
        $update_model:expr,
        $maturity:expr,
        $leaf_catalog:expr,
        $leaf_catalog_state:expr,
        $capabilities:expr,
        $representative_backends:expr,
        $cad_workloads:expr $(,)?
    ) => {
        F {
            id: $id,
            display_name: $display_name,
            domain: $domain,
            owner_crate: $owner_crate,
            authority: $authority,
            update_model: $update_model,
            maturity: $maturity,
            leaf_catalog: $leaf_catalog,
            leaf_catalog_state: $leaf_catalog_state,
            capabilities: $capabilities,
            representative_backends: $representative_backends,
            cad_workloads: $cad_workloads,
        }
    };
}

#[path = "entries/assembly_storage.rs"]
mod assembly_storage;
#[path = "entries/constraints.rs"]
mod constraints;
#[path = "entries/graphs.rs"]
mod graphs;
#[path = "entries/mesh.rs"]
mod mesh;
#[path = "entries/numerics.rs"]
mod numerics;
#[path = "entries/parametric.rs"]
mod parametric;
#[path = "entries/spatial_fields.rs"]
mod spatial_fields;
#[path = "entries/spatial_queries.rs"]
mod spatial_queries;
#[path = "entries/topology.rs"]
mod topology;

/// 跨域结构族的唯一治理目录。
///
/// Registered 仅表示叶级 catalog 已存在；具体后端是否可用必须读取叶级成熟度。
pub const RCMG_STRUCTURE_CATALOG: &[F] = &[
    numerics::NUMERIC_CERTIFIED_REPRESENTATION,
    spatial_queries::SPATIAL_BOUNDS_HIERARCHY,
    spatial_queries::SPATIAL_NEAREST_METRIC,
    spatial_queries::SPATIAL_APPROXIMATE_NEAREST,
    spatial_queries::SPATIAL_REGION_TREE,
    spatial_queries::SPATIAL_GRID_HASH,
    spatial_queries::SPATIAL_INTERVAL_SCAN,
    spatial_queries::SPATIAL_POINT_LOCATION,
    spatial_fields::SPATIAL_VOXEL_FIELD,
    spatial_fields::SPATIAL_TEMPORAL,
    spatial_fields::SPATIAL_SPACE_PARTITION,
    spatial_fields::SPATIAL_ORDERING,
    spatial_fields::SPATIAL_OUT_OF_CORE,
    parametric::PARAMETER_CURVE,
    parametric::PARAMETER_SURFACE,
    parametric::GEOMETRY_PROXIMITY_SUBDIVISION,
    topology::TOPOLOGY_PLANAR_SUBDIVISION,
    topology::TOPOLOGY_MANIFOLD_SURFACE,
    topology::TOPOLOGY_NONMANIFOLD_CELL,
    topology::TOPOLOGY_BREP_ADJACENCY,
    topology::TOPOLOGY_GEOMETRY_CANONICALIZATION,
    topology::TOPOLOGY_BOOLEAN_SET,
    topology::GEOMETRY_IMPLICIT_VOLUME,
    mesh::MESH_CONNECTIVITY,
    mesh::MESH_SUBDIVISION_STENCIL,
    mesh::MESH_MULTIRESOLUTION,
    graphs::GRAPH_SPARSE_STORAGE,
    graphs::GRAPH_DYNAMIC_CONNECTIVITY,
    graphs::GRAPH_DEPENDENCY,
    graphs::GRAPH_REVISION_CACHE,
    numerics::NUMERIC_SPARSE_MATRIX,
    numerics::NUMERIC_SYMBOLIC_FACTORIZATION,
    numerics::NUMERIC_BLOCK_SYSTEM,
    constraints::CONSTRAINT_BIPARTITE_GRAPH,
    constraints::CONSTRAINT_JACOBIAN_PATTERN,
    constraints::CONSTRAINT_DECOMPOSITION,
    constraints::CONSTRAINT_KINEMATIC_GRAPH,
    assembly_storage::ASSEMBLY_OCCURRENCE_GRAPH,
    assembly_storage::STORAGE_PAGED_SPATIAL,
    assembly_storage::STORAGE_LOG_STRUCTURED,
    assembly_storage::IDENTITY_STABLE_HANDLE,
    assembly_storage::IDENTITY_VERSIONED_SNAPSHOT,
    graphs::TIME_SEGMENT_TREE,
];
