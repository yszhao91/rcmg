//! revision 感知的精确拓扑持久命名与演化迁移图。

mod adapter;
mod compose;
mod migration;
mod table;
mod types;
mod validation;

pub use adapter::{ExactFeatureMigrationError, migration_from_feature_result};
pub use migration::ExactTopologyMigration;
pub use table::ExactTopologyNameTable;
pub use types::{
    ExactLineageRelation, ExactMigrationCompositionError, ExactMigrationResolution,
    ExactNamedSubshape, ExactPersistentSubshapeId, ExactSubshapeLineage, ExactSubshapeLocator,
    ExactTopologyMigrationIssue, ExactTopologyMigrationIssueKind,
    ExactTopologyMigrationValidationReport, ExactTopologyNameError, ExactTopologySlot,
};

#[cfg(test)]
mod tests;
