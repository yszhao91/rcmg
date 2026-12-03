//! 网格细分算法与经过预算校验的稳定接口。

mod algorithms;
mod catmull_clark;
mod catmull_halfedge;
mod checked_loop;
mod surface;
mod vertex_links;

pub use algorithms::loop_subdivide;
pub use catmull_clark::{
    CatmullClarkAttributeBudget, CatmullClarkAttributeError, CatmullClarkAttributeLimits,
    CatmullClarkAttributedResult, CatmullClarkAttributes, CatmullClarkBudget, CatmullClarkError,
    CatmullClarkLimits, CatmullClarkOptions, CatmullClarkReport, CatmullClarkResult,
    IndexedPolygonMesh, subdivide_catmull_clark, subdivide_catmull_clark_with_attributes,
};
pub use catmull_halfedge::{catmull_clark_subdivide, catmull_clark_subdivide_checked};
pub use checked_loop::{
    LoopSubdivisionError, LoopSubdivisionLimits, LoopSubdivisionOptions, LoopSubdivisionReport,
    LoopSubdivisionResult, subdivide_loop_triangles,
};
pub use surface::HalfEdgeMesh;

#[cfg(test)]
mod tests;
