//! 删除面 patch 的共享拓扑分析。

mod boundary;
mod model;
mod topology;

pub use model::{
    ExactDeleteFaceAnalysisError, ExactDeleteFaceBoundaryEdge, ExactDeleteFaceBoundaryLoop,
    ExactDeleteFacePatchAnalysis, ExactDeleteFaceSupportKind,
};
pub use topology::analyze_delete_face_patch;
