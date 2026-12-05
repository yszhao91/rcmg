//! 有界的解析几何三角网格生成。

mod box_mesh;
mod capsule;
pub use box_mesh::{BoxMeshError, append_obb_mesh};

pub use capsule::{
    CapsuleMesh, CapsuleMeshError, CapsuleMeshLimits, CapsuleMeshVertex, tessellate_capsule,
};

#[cfg(test)]
mod tests;
