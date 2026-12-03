//! Capsule 参数曲面的有界三角化，供渲染网格和碰撞近似共用。

mod generate;
mod mesh;
mod types;

pub use generate::tessellate_capsule;
pub use types::{CapsuleMesh, CapsuleMeshError, CapsuleMeshLimits, CapsuleMeshVertex};
