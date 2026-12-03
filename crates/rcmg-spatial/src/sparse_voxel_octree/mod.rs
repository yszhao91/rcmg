//! 固定叶深度的稀疏体素八叉树。

mod query;
mod tree;

pub use query::VoxelOctreeBounds;
pub use tree::{SparseVoxelOctree, SparseVoxelOctreeError, VoxelOctreeCoordinate};
