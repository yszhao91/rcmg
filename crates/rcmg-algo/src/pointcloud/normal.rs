//! 点云法线估计：PCA 数值、邻域选择和朝向分别负责。
mod neighborhood;
mod orientation;
mod pca;
#[cfg(test)]
mod tests;

pub use neighborhood::{estimate_normals_knn, estimate_normals_radius};
pub use orientation::orient_normals_towards_viewpoint;
pub use pca::{estimate_normal_pca, try_estimate_normal_pca};
