//! AI 计算适配层
//!
//! 为 AI/ML 提供几何计算支持：
//! - 点云采样、checked PCA 法线与局部点到点 ICP
//! - 数值网格/SDF 运算与差分梯度；没有自动微分图或可微渲染器
//! - 隐式/占用 MLP 的 CPU 前向计算；不含训练过程或预训练模型
//! - pytorch feature 当前为空，不提供 PyTorch 绑定

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

#[cfg(not(feature = "std"))]
extern crate alloc;

/// 点云处理
pub mod pointcloud;

/// 普通数值几何和有限差分；此模块名称不表示已接自动微分运行时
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
