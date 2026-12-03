//! 单条交线链与叶子边界之间的双域认证扫描。

extern crate alloc;

use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_topo::BRepTopology;

use super::{BoundaryMatchScan, BoundarySnapshot};
use super::super::{
    BoundaryIntersectionContext, CertifiedBoundaryReuse, FaceFragmentLineageError,
    MAX_OVERLAP_DIAGNOSTIC_SAMPLES, add_graph_cut, boundary_tolerance, certify_3d,
    parameter_correspondence, spatial_parameter_overlap,
};
use super::super::certified_matches::normalize_certified_matches;
use super::super::curve_overlap::certify_parameter_curve_overlap;
use super::super::overlap_diagnostic::{
    AnalyticSpatialOverlap, WholeBoundaryOverlapContext, analytic_spatial_overlap,
    diagnose_spatial_overlap_rejection, diagnose_whole_boundary_overlap_candidate,
};
use super::super::super::boundary_partition::remap_parameter;
use crate::{
    ExactIntersectionGraph, FaceIntersectionChain, IntersectionMaterializeOptions,
    exact_intersection_curve_brep::brep_curve,
    exact_intersection_pcurve::projected_pcurve_parameterized,
    exact_intersection_trim::FaceParameterization,
};
pub(crate) fn scan_boundary_matches(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: FaceParameterization<'_>,
    boundaries: &BoundarySnapshot,
    options: IntersectionMaterializeOptions,
) -> Result<BoundaryMatchScan, FaceFragmentLineageError> {
    let parent_ranges = parent_parameter_ranges(graph);
    scan_boundary_matches_with_parent_ranges(
        topology,
        graph,
        chain,
        surface,
        boundaries,
        &parent_ranges,
        options,
    )
}

pub(super) fn scan_boundary_matches_with_parent_ranges(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: FaceParameterization<'_>,
    boundaries: &BoundarySnapshot,
    parent_ranges: &[(f32, f32)],
    options: IntersectionMaterializeOptions,
) -> Result<BoundaryMatchScan, FaceFragmentLineageError> {
    let mut graph_cuts = alloc::vec![Vec::<f32>::new(); graph.edges.len()];
    let mut records = Vec::new();
    let mut overlap_diagnostics = Vec::new();
    let mut overlap_candidate_count = 0_usize;
    for ordered in &chain.ordered_edges {
        let edge = graph
            .edges
            .get(ordered.edge_id.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let parent_range = *parent_ranges
            .get(ordered.edge_id.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let (curve, authority_curve_range) = brep_curve(&edge.curve, parent_range)
            .map_err(|_| FaceFragmentLineageError::CurveConversion)?;
        let curve_range = (
            remap_parameter(
                edge.parameter_range.0,
                parent_range,
                authority_curve_range,
            ),
            remap_parameter(
                edge.parameter_range.1,
                parent_range,
                authority_curve_range,
            ),
        );
        let pcurve = projected_pcurve_parameterized(&curve, curve_range, surface, options)
            .map_err(|error| {
                if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
                    std::eprintln!(
                        "RCMG boundary reuse pcurve projection failure: graph_edge={:?}, curve={curve:?}, curve_range={curve_range:?}, error={error:?}",
                        edge.id,
                    );
                }
                FaceFragmentLineageError::ProjectionDiagnostic {
                    graph_edge: edge.id,
                    curve_kind: super::super::super::route_curve_kind(&curve),
                    surface_kind: surface.diagnostic_kind(),
                    range_bits: [curve_range.0.to_bits(), curve_range.1.to_bits()],
                    source: alloc::boxed::Box::new(error),
                }
            })?;
        let mut matches = Vec::new();
        for boundary_index in boundaries.candidates.query(
            &curve,
            curve_range,
            options.geometric_tolerance,
        ) {
            let boundary = &boundaries.occurrences[boundary_index];
            let boundary_edge = topology
                .edges
                .get(boundary.edge_id.0)
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            let overlap_tolerance = boundary_tolerance::certified_affine_boundary_tolerance(
                topology,
                &curve,
                curve_range,
                boundary_edge,
                boundary.parameter_range,
                options.geometric_tolerance,
            )?;
            let overlap_options = IntersectionMaterializeOptions {
                geometric_tolerance: overlap_tolerance,
                ..options
            };
            let overlap = match analytic_spatial_overlap(
                &curve,
                curve_range,
                &boundary_edge.curve,
                boundary.parameter_range,
                overlap_tolerance,
            ) {
                AnalyticSpatialOverlap::Certified(overlap) => overlap,
                AnalyticSpatialOverlap::Rejected => continue,
                AnalyticSpatialOverlap::Unsupported => {
                    if let Some(overlap) = spatial_parameter_overlap::recover_containment_overlap(
                        &curve,
                        curve_range,
                        &boundary_edge.curve,
                        boundary.parameter_range,
                        overlap_tolerance,
                    ) {
                        overlap
                    } else {
                    let overlap = certify_parameter_curve_overlap(
                        &pcurve,
                        curve_range,
                        &boundary.curve,
                        boundary.parameter_range,
                        surface.u_period(),
                        options.parameter_tolerance,
                    )
                    .map_err(|failure| {
                        FaceFragmentLineageError::BoundaryIntersectionDetailed(
                            BoundaryIntersectionContext {
                                graph_edge: ordered.edge_id,
                                boundary_edge: boundary.edge_id,
                                first: &pcurve,
                                first_range: curve_range,
                                second: &boundary.curve,
                                second_range: boundary.parameter_range,
                                period: surface.u_period(),
                            }
                            .diagnostic(failure),
                        )
                    })?;
                    if let Some(overlap) = overlap {
                        overlap
                    } else {
                    let probe = diagnose_whole_boundary_overlap_candidate(
                        WholeBoundaryOverlapContext {
                            topology,
                            edge,
                            source_curve: &curve,
                            source_pcurve: &pcurve,
                            source_range: curve_range,
                            boundary,
                            period: surface.u_period(),
                            options: overlap_options,
                        },
                    )?;
                        match probe.certified_overlap {
                            Some(overlap) => overlap,
                            None => {
                                overlap_candidate_count += 1;
                                record_overlap_diagnostic(
                                    &mut overlap_diagnostics,
                                    probe.diagnostic,
                                );
                                continue;
                            }
                        }
                    }
                    }
                }
            };
            if !certify_3d(
                topology,
                edge,
                &curve,
                curve_range,
                boundary,
                overlap,
                overlap_options,
            )? {
                overlap_candidate_count += 1;
                record_overlap_diagnostic(
                    &mut overlap_diagnostics,
                    diagnose_spatial_overlap_rejection(
                        WholeBoundaryOverlapContext {
                            topology,
                            edge,
                            source_curve: &curve,
                            source_pcurve: &pcurve,
                            source_range: curve_range,
                            boundary,
                            period: surface.u_period(),
                            options: overlap_options,
                        },
                        overlap,
                    )?,
                );
                continue;
            }
            let graph_range = (
                remap_parameter(overlap.first.0, curve_range, edge.parameter_range),
                remap_parameter(overlap.first.1, curve_range, edge.parameter_range),
            );
            matches.push(CertifiedBoundaryReuse::new_from_graph_ordered_brep_parameters(
                edge,
                graph_range,
                boundary.edge_id,
                overlap.second,
                boundary.parameter_range,
                chain.face,
                boundary.leaf_face,
            ));
        }
        let mut matches = normalize_certified_matches(
            topology,
            edge,
            matches,
            options.geometric_tolerance,
        )?;
        parameter_correspondence::attach_piecewise_parameterizations(
            topology,
            graph,
            &mut matches,
            options.geometric_tolerance,
        )?;
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() && !matches.is_empty() {
            let summary = matches
                .iter()
                .map(|record| {
                    (
                        record.brep_edge,
                        record.graph_subrange,
                        record.brep_subrange,
                        record.reversed,
                    )
                })
                .collect::<Vec<_>>();
            eprintln!(
                "RCMG certified boundary matches: graph_edge={:?}, graph_range={:?}, matches={summary:?}",
                edge.id,
                edge.parameter_range,
            );
        }
        if matches.is_empty() {
            continue;
        }
        for record in &matches {
            add_graph_cut(
                graph,
                ordered.edge_id,
                record.graph_subrange.0,
                &mut graph_cuts,
            );
            add_graph_cut(
                graph,
                ordered.edge_id,
                record.graph_subrange.1,
                &mut graph_cuts,
            );
        }
        records.extend(matches);
    }
    Ok(BoundaryMatchScan {
        graph_cuts,
        records,
        overlap_diagnostics,
        overlap_candidate_count,
    })
}

pub(super) fn range_contains(range: (f32, f32), parameter: f32) -> bool {
    parameter >= range.0.min(range.1) && parameter <= range.0.max(range.1)
}

/// 一次汇总父边与连续 strand 的权威参数域，再按当前图边编号展开为直接索引。
pub(super) fn parent_parameter_ranges(graph: &ExactIntersectionGraph) -> Vec<(f32, f32)> {
    let mut grouped = BTreeMap::<
        (crate::IntersectionParentEdgeId, crate::IntersectionStrandId),
        (f32, f32),
    >::new();
    for edge in &graph.edges {
        let range = (
            edge.parameter_range.0.min(edge.parameter_range.1),
            edge.parameter_range.0.max(edge.parameter_range.1),
        );
        grouped
            .entry((edge.parent_edge, edge.strand_id))
            .and_modify(|domain| {
                domain.0 = domain.0.min(range.0);
                domain.1 = domain.1.max(range.1);
            })
            .or_insert(range);
    }
    graph
        .edges
        .iter()
        .map(|edge| {
            *grouped
                .get(&(edge.parent_edge, edge.strand_id))
                .expect("每条图边必须存在刚汇总的父参数域")
        })
        .collect()
}

pub(crate) fn parent_parameter_range(
    graph: &ExactIntersectionGraph,
    edge: &crate::ExactIntersectionEdge,
) -> (f32, f32) {
    graph
        .edges
        .iter()
        .filter(|candidate| {
            candidate.parent_edge == edge.parent_edge && candidate.strand_id == edge.strand_id
        })
        .fold(
            (f32::INFINITY, f32::NEG_INFINITY),
            |(minimum, maximum), candidate| {
                (
                    minimum.min(
                        candidate
                            .parameter_range
                            .0
                            .min(candidate.parameter_range.1),
                    ),
                    maximum.max(
                        candidate
                            .parameter_range
                            .0
                            .max(candidate.parameter_range.1),
                    ),
                )
            },
        )
}

fn record_overlap_diagnostic(
    diagnostics: &mut Vec<super::super::super::WholeBoundaryOverlapCandidateDiagnostics>,
    diagnostic: super::super::super::WholeBoundaryOverlapCandidateDiagnostics,
) {
    let score = overlap_diagnostic_score(&diagnostic);
    if diagnostics.len() < MAX_OVERLAP_DIAGNOSTIC_SAMPLES {
        diagnostics.push(diagnostic);
    } else if overlap_diagnostic_score(
        diagnostics
            .last()
            .expect("达到诊断采样上限时必须存在末项"),
    ) > score
    {
        *diagnostics
            .last_mut()
            .expect("达到诊断采样上限时必须存在末项") = diagnostic;
    } else {
        return;
    }
    diagnostics.sort_by(|first, second| {
        overlap_diagnostic_score(first)
            .total_cmp(&overlap_diagnostic_score(second))
            .then_with(|| first.brep_edge.0.cmp(&second.brep_edge.0))
    });
}

fn overlap_diagnostic_score(
    diagnostic: &super::super::super::WholeBoundaryOverlapCandidateDiagnostics,
) -> f32 {
    diagnostic
        .max_parameter_residual_bits
        .or(diagnostic.max_geometric_residual_bits)
        .map(f32::from_bits)
        .unwrap_or(f32::INFINITY)
}
