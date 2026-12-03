//! 专业装配文档聚合根门面。

mod access;
mod component_ops;
mod configuration_ops;
mod metadata;
mod model;
mod reference;
mod relation_ops;
mod services;
mod sequence_ops;

pub use metadata::{AssemblyMetadata, AssemblyStatistics};
pub use model::{Assembly, AssemblyId, PartId};
pub use reference::{PartFormat, PartReference};
pub use sequence_ops::AssemblySequenceDocumentError;

#[cfg(test)]
#[path = "document/tests.rs"]
mod tests;
