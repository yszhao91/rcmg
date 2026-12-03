//! 约束系统共享的结构层。

mod catalog;
mod dm_decomposition;
mod incidence_graph;
mod region_partition;
mod region_snapshot;
mod sparse_jacobian;

pub use catalog::{
    ConstraintStructureDescriptor, CONSTRAINT_LEAF_STRUCTURE_CATALOG, CONSTRAINT_STRUCTURE_CATALOG,
};
pub use dm_decomposition::{
    decompose_incidence_graph, ConstraintVariableMatch, DmNodeSet, DulmageMendelsohnDecomposition,
};
pub use incidence_graph::{
    ConstraintIncidenceGraph, ConstraintNodeId, ConstraintRegion, IncidenceGraphError,
    VariableNodeId,
};
pub use region_snapshot::ConstraintRegionSnapshot;
pub use sparse_jacobian::{
    ConstraintBlockSpec, JacobianBlockPattern, SparseJacobianPattern, SparseJacobianPatternError,
    VariableBlockSpec,
};
