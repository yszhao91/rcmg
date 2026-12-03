//! 有界的解析几何三角网格生成。

mod capsule;

pub use capsule::{
    CapsuleMesh, CapsuleMeshError, CapsuleMeshLimits, CapsuleMeshVertex, tessellate_capsule,
};

#[cfg(test)]
mod tests;
