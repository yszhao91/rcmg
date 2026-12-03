//! 支持非流形邻接的 radial-edge 拓扑结构。

mod command;
mod edit;
mod query;
mod topology;
mod transaction;
mod types;
mod validation;

pub use command::{
    RadialTopologyCommand, RadialTopologyCommandBatchError, RadialTopologyCommandBatchReport,
    apply_radial_topology_commands,
};
pub use query::RadialEdgeClass;
pub use topology::RadialEdgeTopology;
pub use transaction::{
    RadialTopologyCommitError, RadialTopologyCommitReport, RadialTopologyStatistics,
    RadialTopologyTransaction,
};
pub use types::{
    RadialEdge, RadialEdgeClosure, RadialEdgeId, RadialEdgeUse, RadialFace, RadialFaceId,
    RadialLoop, RadialLoopId, RadialLoopRole, RadialOrientation, RadialTopologyError, RadialUseId,
    RadialVertex, RadialVertexId,
};
pub use validation::{
    RadialTopologyEntity, RadialValidationIssue, RadialValidationIssueKind, RadialValidationReport,
};
