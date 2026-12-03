//! 同一Network来源政策的Split入口装配；预算/残差原留，数值与事务只在公共Topo Owner。
use super::super::super::input::LineLengthPolicy;
use super::super::{Budget, Error};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, EdgeSplitBatchResult, EdgeSplitBudget, EdgeSplitRequest};

pub(super) fn apply(
    topology: &mut BRepTopology,
    requests: &[EdgeSplitRequest<'_>],
    points: &[XYZ<f32>],
    tolerance: f32,
    budget: Budget,
    policy: LineLengthPolicy,
) -> Result<EdgeSplitBatchResult, Error> {
    let budget = EdgeSplitBudget {
        max_input_elements: budget.max_source_elements,
        max_edges: match policy {
            LineLengthPolicy::SourceResolution => budget.max_plane_edges.min(64),
            LineLengthPolicy::RepresentedNonzero => budget.max_plane_edges,
        },
        max_points: budget.max_arrangement_half_edges,
        max_new_vertices: budget.max_source_elements,
        max_loop_occurrences: budget.max_source_elements,
        max_pcurves: budget.max_source_elements,
    };
    // 原patch/open Network显式Metric；只有新regions的已获完整证书Network保正间距。
    let split = match policy {
        LineLengthPolicy::SourceResolution => {
            rcmg_topo::split_brep_edges(topology, requests, points, tolerance, budget)
        }
        LineLengthPolicy::RepresentedNonzero => {
            rcmg_topo::split_brep_edges_with_spacing::<rcmg_topo::CertifiedLineSpacing>(
                topology, requests, points, tolerance, budget,
            )
        }
    };
    split.map_err(|error| match error {
        rcmg_topo::EdgeSplitBatchError::BudgetExceeded => Error::Budget,
        other => Error::Split(other),
    })
}
