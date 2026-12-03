//! AI 计算适配层
//!
//! 为 AI/ML 提供几何计算支持：
//! - 点云处理（采样、法线估计、ICP 配准、分割）
//! - 可微分几何（可微分网格、可微分渲染、可微分 SDF）
//! - 神经几何（隐式表示、占用网络、NeRF 基础）
//! - 张量互操作（PyTorch 绑定、类型转换）

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

#[cfg(not(feature = "std"))]
extern crate alloc;

/// 点云处理
pub mod pointcloud;

/// 可微分几何
pub mod differentiable;

/// 神经几何
pub mod neural;

pub use pointcloud::icp::{ICPResult, icp};
pub use pointcloud::normal::{
    estimate_normal_pca, estimate_normals_knn, estimate_normals_radius,
    orient_normals_towards_viewpoint,
};
pub use pointcloud::sampling::{
    poisson_disk_sample, random_sample, uniform_sample, voxel_grid_sample,
};
