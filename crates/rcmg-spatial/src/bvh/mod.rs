//! 通用BVH唯一Owner；入口只声明模块与公开原类型。
mod builder;
mod capacity;
mod checked;
mod index;
mod query;
mod tree;
mod types;

pub use index::{BvhIndex, BvhIndexError, SpatialPrimitive};
pub use types::{BVH, BVHNode, BvhBuildOptions, BvhBuildStrategy};
