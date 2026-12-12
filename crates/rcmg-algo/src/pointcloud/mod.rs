//! 通用点云采样、PCA法线和配准；跨领域公共算法唯一Owner，不依赖AI或Autonomous。
mod numerics;
mod rigid;
pub use numerics::PointCloudError;
pub mod icp;
pub mod ndt;
pub mod normal;
pub mod sampling;

// 既有便利导出随唯一正文迁入，不保留旧AI路径转发。
pub use icp::{ICPResult, icp};
pub use normal::{
    estimate_normal_pca, estimate_normals_knn, estimate_normals_radius,
    orient_normals_towards_viewpoint,
};
pub use sampling::{poisson_disk_sample, random_sample, uniform_sample, voxel_grid_sample};
