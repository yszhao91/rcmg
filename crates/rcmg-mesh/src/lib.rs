//! 网格处理
//!
//! 提供离散几何表示：
//! - 数据结构（半边结构、邻接表、索引网格）
//! - 已实现的Loop、Catmull-Clark及部分属性细分
//! - 简化算法（二次误差度量、边折叠）
//! - 平滑算法（拉普拉斯、双边滤波）
//! - 基本邻域与法向处理；几何查询复用Geometry/Spatial
//!
//! 通用连续测地、UV展开、重网格化和Doo-Sabin未由本包当前导出实现。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

pub mod constrained;
pub mod displacement;
pub mod halfedge;
pub mod isosurface;
pub mod measurement;
pub mod neighborhood;
pub mod normal;
pub mod orientation;
pub mod presentation;
pub mod primitives;
pub mod simplification;
pub mod structure;
pub mod subdivision;
pub mod triangulation;

pub use constrained::{
    PlanarConstrainedTriangle, PlanarConstraint, PlanarConstraintError, PlanarConstraintLimits,
    PlanarConstraintUse, PlanarConstraintWorkError, triangulate_planar_constraints,
    triangulate_planar_constraints_with_work,
};
pub use halfedge::{Face, Halfedge, HalfedgeMesh, MeshStats, Vertex};
pub use presentation::{
    MeshPresentation, MeshPresentationError, MeshPresentationOptions, build_mesh_presentation,
    build_source_mesh_presentation,
};
pub use primitives::{
    CapsuleMesh, CapsuleMeshError, CapsuleMeshLimits, CapsuleMeshVertex, tessellate_capsule,
};
pub use simplification::{
    IndexedTriangleMesh, MeshSimplificationError, MeshSimplificationLimits,
    MeshSimplificationOptions, MeshSimplificationReport, MeshSimplificationResult,
    mesh_content_fingerprint, simplify_indexed_triangle_mesh,
    simplify_indexed_triangle_mesh_with_limits,
};
pub use structure::{MESH_LEAF_STRUCTURE_CATALOG, MESH_STRUCTURE_CATALOG, MeshStructureDescriptor};
pub use subdivision::{
    CatmullClarkAttributeBudget, CatmullClarkAttributeError, CatmullClarkAttributeLimits,
    CatmullClarkAttributedResult, CatmullClarkAttributes, CatmullClarkBudget, CatmullClarkError,
    CatmullClarkLimits, CatmullClarkOptions, CatmullClarkReport, CatmullClarkResult, HalfEdgeMesh,
    IndexedPolygonMesh, LoopSubdivisionError, LoopSubdivisionLimits, LoopSubdivisionOptions,
    LoopSubdivisionReport, LoopSubdivisionResult, catmull_clark_subdivide,
    catmull_clark_subdivide_checked, loop_subdivide, subdivide_catmull_clark,
    subdivide_catmull_clark_with_attributes, subdivide_loop_triangles,
};
pub use triangulation::{
    CertifiedF32Boundary, MetricBoundary, PlanarPolygonVertex, PolygonBoundaryPolicy,
    PolygonBoundarySide, PolygonBoundaryTriangle, PolygonTriangulationError,
    PolygonTriangulationOptions, PolygonWorkError, triangulate_planar_polygon,
    triangulate_planar_polygon_with_boundary, triangulate_planar_polygon_with_provenance,
    triangulate_planar_polygon_with_provenance_and_work, triangulate_planar_polygon_with_work,
    triangulate_planar_polygon_with_work_and_boundary, triangulate_polygon_3d_with_work,
    triangulate_simple_polygon_3d,
};

pub use displacement::{
    MeshDisplacementBudget, MeshDisplacementError, MeshDisplacementLimits,
    displace_vertices_by_face_normals,
};
pub use normal::{MeshNormalError, polygon_unit_normal};
