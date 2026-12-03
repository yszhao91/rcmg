//! 精确 B-Rep、持久名称和迁移图的原子版本化文档。

mod document;
mod edit;
mod query;
mod types;

pub use document::ExactTopologyDocument;
pub use edit::ExactTopologyDocumentEdit;
pub use types::{ExactTopologyCommitReport, ExactTopologyDocumentError, ExactTopologySnapshot};

#[cfg(test)]
mod tests;
