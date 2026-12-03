//! B-Rep 顶点、边、面的稳定 ID 射线拾取索引。

mod bounded_candidates;
mod build;
mod candidates;
mod geometry;
mod ray;
mod scene;
mod types;
mod volume;

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_geometry::AABB;
use rcmg_spatial::AdaptiveBoundsIndex;

use geometry::{bounds, triangle_intersects_volume};
pub use rcmg_spatial::query_work::{
    SpatialQueryBudget, SpatialQueryWorkError, SpatialQueryWorkKind,
};
pub use scene::BRepPickSceneIndex;
pub use types::{
    BRepPickElement, BRepPickError, BRepPickGeometry, BRepPickHit, BRepPickOptions,
    BRepRayPickQuery, BRepVolumePickHit, BRepVolumePickQuery,
};

// 保持场景索引的模块级重导出契约，同时避免私有父模块中的重导出被视为未使用。
const _: Option<BRepPickSceneIndex<usize>> = None;

/// 对一个不可变精确 B-Rep 建立的子拓扑拾取快照。
#[derive(Debug, Clone)]
pub struct BRepPickIndex {
    model_bounds: Option<AABB>,
    vertices: Vec<XYZ<f32>>,
    edge_polylines: Vec<Vec<XYZ<f32>>>,
    face_triangles: Vec<Vec<[XYZ<f32>; 3]>>,
    vertex_index: Option<AdaptiveBoundsIndex<usize>>,
    edge_index: Option<AdaptiveBoundsIndex<usize>>,
    face_index: Option<AdaptiveBoundsIndex<usize>>,
    options: BRepPickOptions,
}

fn element_key(element: BRepPickElement) -> (u8, usize) {
    match element {
        BRepPickElement::Vertex(id) => (0, id.0),
        BRepPickElement::Edge(id) => (1, id.0),
        BRepPickElement::Face(id) => (2, id.0),
    }
}
