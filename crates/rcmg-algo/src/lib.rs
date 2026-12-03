//! 高级算法
//!
//! 提供复杂几何算法：
//! - 布尔运算（并集、交集、差集）
//! - 偏移算法（曲线偏移、曲面偏移、实体偏移）
//! - 倒角圆角（边倒角、边圆角、可变半径圆角）
//! - 网格处理（重网格化、修复、优化）
//! - 约束求解（几何约束、装配约束）
//! - 碰撞检测（宽相、窄相、连续碰撞）

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

pub mod boolean;
pub mod fillet;
pub mod mesh_processing;
pub mod offset;
pub mod structure_catalog;

// 重新导出布尔运算模块
pub use boolean::{BooleanError, BooleanOp};

// 重新导出偏移算法
pub use offset::{
    OffsetCurve, OffsetSurface, adaptive_offset_curve, offset_curve, offset_planar_curve,
    offset_solid, offset_surface,
};

// 重新导出倒角圆角算法
pub use fillet::{
    FilletParams, FilletType, adaptive_fillet, asymmetric_chamfer, blend_fillets, chamfer_edge,
    fillet_edge, fillet_vertex, variable_radius_fillet,
};

// 重新导出网格处理
pub use mesh_processing::{Mesh, MeshTriangle, MeshVertex};
pub use structure_catalog::{
    ALGORITHM_LEAF_STRUCTURE_CATALOG, ALGORITHM_STRUCTURE_CATALOG, AlgorithmStructureDescriptor,
};
