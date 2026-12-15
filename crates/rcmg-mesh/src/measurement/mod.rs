//! 三角边界的表面与单位密度体积分，唯一通用正文。
//!
//! 借用 Core XYZ 和原索引，不焊接、不更换作者身份。输入长度统一为 L
//! （Xor 为 m），面积 L²、体积 L³、单位密度惯性 L⁵。f32 输入显式提升到
//! f64 累加，f64 输入不窄化；返回值不恢复输入已丢失的精度。
//!
//! `integrate_triangle_boundary` 只验证数值、索引和预算。物理解释要求调用方
//! 已证明闭合、相容绕序、无自交和空腔方向；不提供拓扑或嵌入证书。
//! CAD 负责原作者认证，Topo 负责派生壳的关联和定向。
mod earthwork;
mod integration;
mod moments;
mod types;
mod validation;

pub use earthwork::{EarthworkGrid, HeightfieldEarthwork};
pub use integration::{
    integrate_triangle_boundary, integrate_triangle_boundary_with_work, measure_triangle_surface,
    measure_triangle_surface_with_work,
};
pub use types::{
    BoundaryMassProperties, MeshMeasureError, MeshMeasureOptions, MeshMeasureWorkError,
    SurfaceProperties,
};
