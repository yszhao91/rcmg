//! 几何描述层门面。

/// 基础几何图元、认证谓词、距离、投影与相交。
pub mod primitives {
    pub use rcmg_geometry::*;
}
/// 参数曲线。
pub mod curve {
    pub use rcmg_curve::*;
}
/// 参数曲面。
pub mod surface {
    pub use rcmg_surface::*;
}
/// 网格数据结构。
pub mod mesh {
    pub use rcmg_mesh::*;
}
/// 拓扑数据结构。
pub mod topology {
    pub use rcmg_topo::*;
}
