//! 稀疏体素 brick map 与窄带有符号距离场。

mod field;
mod sdf;

pub use field::{SparseVoxelError, SparseVoxelField, VoxelBrickCoordinate, VoxelCoordinate};
pub use sdf::{NarrowBandSdf, NarrowBandSdfError, NarrowBandSdfSample};
