//! 原生参数批切边；显式共享顶点，统一维护所有环与参数曲线出现。
mod batch;
mod legacy;
mod spacing;
mod types;

pub use batch::{split_brep_edges, split_brep_edges_with_spacing};
pub use legacy::{split_brep_edge, split_brep_edge_in_place};
pub use spacing::{CertifiedLineSpacing, EdgeSplitSpacingPolicy, ToleranceSpacing};
pub use types::{
    EdgeSplitBatchError, EdgeSplitBatchResult, EdgeSplitBudget, EdgeSplitError, EdgeSplitMapping,
    EdgeSplitPoint, EdgeSplitRequest, EdgeSplitResult, EdgeSplitVertex, EdgeSplitVertexPoint,
};

#[cfg(test)]
mod tests;
