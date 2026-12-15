//! 参数化实体、原生直接几何与曲面建模。

#[cfg(feature = "std")]
pub mod civil;

/// 无特征图的原生直接作者源、稳定引用与原子几何修改。
pub mod direct {
    pub use crate::direct_body_source::*;
}

/// 参数、表达式、特征树与重建状态。
pub mod parametric {
    pub use crate::features_parametric::*;
    pub use crate::features_parametric_extended::*;
    pub use crate::parametric::*;
}

/// 基础实体特征。
pub mod solid {
    pub use crate::chamfer::*;
    pub use crate::draft::*;
    pub use crate::features::*;
    pub use crate::fillet::*;
    pub use crate::hole::*;
    pub use crate::rib::*;
    pub use crate::shell::*;
}

/// 具有解析支撑面的精确基本实体。
pub mod primitives {
    pub use crate::exact_primitives::*;
}

/// 扫掠、放样与旋转。
pub mod generated {
    pub use crate::exact_loft::*;
    pub use crate::exact_revolve::*;
    pub use crate::exact_sweep::*;
    pub use crate::loft::*;
    pub use crate::sweep::*;
}

/// 齿轮参数、派生尺寸与标准齿形曲线。
pub mod gearing {
    pub use crate::gearing::*;
}

/// 标准件目录、包络和可配合接口。
pub mod standard_parts {
    pub use crate::standard_parts::*;
}

/// 直接编辑、镜像、阵列与网格适配操作。
pub mod edit {
    pub use crate::direct_edit::*;
    pub use crate::mesh_blend::*;
    pub use crate::mesh_draft::*;
    pub use crate::mesh_instance::*;
    pub use crate::mesh_split::*;
    pub use crate::mirror::*;
    pub use crate::pattern::*;
}
