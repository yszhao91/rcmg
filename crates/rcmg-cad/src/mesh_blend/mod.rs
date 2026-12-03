//! 基于三角实体语义面的边圆角与倒角内核。

mod build;
mod math;
mod selection;
mod types;

pub use build::blend_mesh_edges;
pub use selection::resolve_mesh_blend_selection;
pub use types::{
    MeshBlendEdge, MeshBlendError, MeshBlendParams, MeshBlendProfile, MeshBlendResult,
    MeshBlendSelection, MeshBlendSemanticFace,
};
