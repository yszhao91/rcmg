//! rcmg-game：游戏引擎适配层
//!
//! 为实时游戏引擎提供高层抽象：
//! - Transform 系统（TRS 变换）
//! - 包围体（AABB, OBB, Sphere）
//! - 射线与相交测试
//! - 相机与视锥体

pub mod animation;
pub mod ballistics;
pub mod camera;
pub mod color;
pub mod coordinate;
pub mod dual_quat;
pub mod frustum;
pub mod graph;
pub mod interpolation;
pub mod interpolation_extended;
pub mod intersection;
pub mod noise_advanced;
pub mod noise_texture;
pub mod pcg;
pub mod procgen;
pub mod sampling;
pub mod scatter;
pub mod spring_damper;
pub mod steering;
pub mod transform;
pub mod triangle;
pub mod volume;

// 重新导出 rcmg-core 的类型（方便使用）
pub use rcmg_core::{FloatScalar, Mat3, Mat4, Quat, Scalar, XY, XYZ, XYZW};

/// 2D vector with f32 components
pub type Vec2 = rcmg_core::XY<f32>;
/// 3D vector with f32 components
pub type Vec3 = rcmg_core::XYZ<f32>;
/// 4D vector with f32 components
pub type Vec4 = rcmg_core::XYZW<f32>;

/// 2D vector with f64 components
pub type DVec2 = rcmg_core::XY<f64>;
/// 3D vector with f64 components
pub type DVec3 = rcmg_core::XYZ<f64>;
/// 4D vector with f64 components
pub type DVec4 = rcmg_core::XYZW<f64>;

/// 2D vector with i32 components
pub type IVec2 = rcmg_core::XY<i32>;
/// 3D vector with i32 components
pub type IVec3 = rcmg_core::XYZ<i32>;

/// 2D vector with u32 components
pub type UVec2 = rcmg_core::XY<u32>;
/// 3D vector with u32 components
pub type UVec3 = rcmg_core::XYZ<u32>;

// 导出核心类型
pub use camera::{OrthographicCamera, PerspectiveCamera};
pub use frustum::{ClipDepthRange, Frustum, FrustumBuildError};
pub use transform::Transform;

// 重新导出 rcmg-geometry 的统一类型（推荐使用）
pub use rcmg_geometry::{Plane, Ray, AABB};

/// 负 X 轴单位向量 (-1, 0, 0)
pub const NEG_X: Vec3 = Vec3 {
    x: -1.0,
    y: 0.0,
    z: 0.0,
};
/// 负 Y 轴单位向量 (0, -1, 0)
pub const NEG_Y: Vec3 = Vec3 {
    x: 0.0,
    y: -1.0,
    z: 0.0,
};
/// 负 Z 轴单位向量 (0, 0, -1)
pub const NEG_Z: Vec3 = Vec3 {
    x: 0.0,
    y: 0.0,
    z: -1.0,
};
