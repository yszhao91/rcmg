//! 高级算法
//!
//! 提供网格布尔、点集DT、恒半径点列圆角、点云和基本网格清理。
//! 闭合平面材料偏移由Topo提供；一般等距实体壳、变半径实体过渡和重网格化尚未完整实现；
//! 约束、装配与碰撞由对应Owner负责，不能以本模块标题认定已交付。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

pub mod boolean;
pub mod delaunay2;
pub mod fillet;
pub mod mesh_processing;
pub mod pointcloud;
pub mod structure_catalog;
pub mod vector_tile;

// 重新导出布尔运算模块
pub use boolean::BooleanError;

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
