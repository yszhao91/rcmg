//! 有向三角边界的索引重建；显式清理与严格重建职责分离。
mod builder;
mod cleanup;
mod error;
mod indexed_weld;
mod mesh;
mod queries;
mod types;
mod validation;

pub use builder::TopologyBuilder;
pub use error::TopologyRebuildError;
pub use types::{Edge, Face, TopologyMesh, TopologyValidation, VertexIndex};

#[cfg(test)]
use rcmg_core::XYZ;
#[cfg(test)]
use rcmg_spatial::Triangle;
#[cfg(test)]
mod tests;
