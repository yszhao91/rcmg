//! 来源交线 p-curve 与当前叶子面实际参数边界的直接求交和权威图细分。

extern crate alloc;

mod curve_curve_refinement;
mod intersection;
mod refinement_merge;

pub(crate) use refinement_merge::merge_graph_refinements;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod domain_sampling_tests;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, EdgeId, ExactParameterFaceDomain, FaceId, PCurveDomainError,
    PCurveDomainOptions, ParameterFaceLocation, ParametricCurve2D, TessellatedParameterFace,
};

use super::boundary_intersection_diagnostic::pcurve_native_domain;
use super::{
    BoundaryCutDiagnostics, BoundaryDomainSamplingDiagnostics, BoundaryIntersectionContext,
    BoundaryIntersectionStage, BoundaryPCurveCandidateDiagnostics, GraphRebuildDiagnostics,
    ParametricCurve2DKind,
};
use crate::{
    ExactIntersectionGraph, FaceFragmentLineage,
    FaceFragmentLineageError, FaceIntersectionChain, IntersectionEdgeId,
    IntersectionMaterializeOptions, MaterializedIntersectionEdge,
    exact_intersection_curve_brep::brep_curve,
    exact_intersection_pcurve::projected_pcurve_parameterized,
    exact_numeric_tolerance::accumulated_tolerance_budget,
};
use crate::exact_intersection_trim::FaceParameterization;

use curve_curve_refinement::refine_transverse_curve_parameters;
use intersection::{BoundaryCurveIntersectionError, intersect_parameter_curves};

#[cfg(test)]
mod rebuild_tests;

#[derive(Clone)]
struct LeafBoundary {
    leaf_face: FaceId,
    edge_id: EdgeId,
    curve: ParametricCurve2D,
    parameter_range: (f32, f32),
}

pub(super) fn refine_graph_for_chain(
    lineage: &FaceFragmentLineage,
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: FaceParameterization<'_>,
    materialized_edges: &[MaterializedIntersectionEdge],
    options: IntersectionMaterializeOptions,
) -> Result<ExactIntersectionGraph, FaceFragmentLineageError> {
    let boundaries = leaf_boundaries(topology, lineage)?;
    let mut cuts = alloc::vec![Vec::<f32>::new(); graph.edges.len()];
    let mut candidate_count = 0_usize;
    let mut residual_rejections = 0_usize;
    let mut minimum_residual =
        None::<(f32, f32, IntersectionEdgeId, EdgeId, f32, f32)>;
    let mut endpoint_candidates = 0_usize;
    let domains = leaf_domains(topology, lineage, surface.u_period(), options)?;
    let mut domain_samples = DomainSampleDiagnostics::default();
    for ordered in &chain.ordered_edges {
        let graph_edge = graph
            .edges
            .get(ordered.edge_id.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let (curve, curve_range) = brep_curve(&graph_edge.curve, graph_edge.parameter_range)
            .map_err(|_| FaceFragmentLineageError::CurveConversion)?;
        let pcurve = projected_pcurve_parameterized(&curve, curve_range, surface, options)
            .map_err(|source| FaceFragmentLineageError::ProjectionDiagnostic {
                graph_edge: ordered.edge_id,
                curve_kind: super::route_curve_kind(&curve),
                surface_kind: surface.diagnostic_kind(),
                range_bits: [curve_range.0.to_bits(), curve_range.1.to_bits()],
                source: alloc::boxed::Box::new(source),
            })?;
        classify_interior_samples(
            graph_edge,
            &pcurve,
            curve_range,
            &domains,
            &boundaries,
            surface.u_period(),
            &mut domain_samples,
        )?;
        for boundary in &boundaries {
            let intersections = intersect_parameter_curves(
                &pcurve,
                curve_range,
                &boundary.curve,
                boundary.parameter_range,
                surface.u_period(),
                options.parameter_tolerance,
                options.max_depth,
            )
            .map_err(|error| {
                map_intersection_error(error, BoundaryIntersectionContext {
                    graph_edge: graph_edge.id,
                    boundary_edge: boundary.edge_id,
                    first: &pcurve,
                    first_range: curve_range,
                    second: &boundary.curve,
                    second_range: boundary.parameter_range,
                    period: surface.u_period(),
                })
            })?;
            for intersection in intersections {
                candidate_count += 1;
                let source_parameter = remap_parameter(
                    intersection.first,
                    curve_range,
                    graph_edge.parameter_range,
                );
                let boundary_edge = topology
                    .edges
                    .get(boundary.edge_id.0)
                    .ok_or(FaceFragmentLineageError::InvalidInput)?;
                let initial_source_point = graph_edge.curve.evaluate(source_parameter);
                let initial_boundary_point =
                    rcmg_topo::evaluate_curve(&boundary_edge.curve, intersection.second);
                let candidate_tolerance = accumulated_tolerance_budget(
                    0.0,
                    options.geometric_tolerance,
                    initial_source_point,
                    initial_boundary_point,
                )
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
                let Some((source_parameter, boundary_parameter)) =
                    refine_transverse_curve_parameters(
                        &graph_edge.curve,
                        graph_edge.parameter_range,
                        &boundary_edge.curve,
                        boundary.parameter_range,
                        source_parameter,
                        intersection.second,
                        candidate_tolerance,
                    )
                else {
                    record_minimum_residual(
                        &mut minimum_residual,
                        (initial_source_point - initial_boundary_point).length(),
                        candidate_tolerance,
                        ordered.edge_id,
                        boundary.edge_id,
                        source_parameter,
                        intersection.second,
                    );
                    residual_rejections += 1;
                    continue;
                };
                let source_point = graph_edge.curve.evaluate(source_parameter);
                let boundary_point =
                    rcmg_topo::evaluate_curve(&boundary_edge.curve, boundary_parameter);
                let residual_budget = accumulated_tolerance_budget(
                    0.0,
                    options.geometric_tolerance,
                    source_point,
                    boundary_point,
                )
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
                if (source_point - boundary_point).length() > residual_budget {
                    record_minimum_residual(
                        &mut minimum_residual,
                        (source_point - boundary_point).length(),
                        residual_budget,
                        ordered.edge_id,
                        boundary.edge_id,
                        source_parameter,
                        boundary_parameter,
                    );
                    residual_rejections += 1;
                    continue;
                }
                if !add_interior_cut(graph, ordered.edge_id, source_parameter, &mut cuts) {
                    endpoint_candidates += 1;
                }
                if let Some(mapping) = materialized_edges
                    .iter()
                    .find(|mapping| mapping.brep_edge == boundary.edge_id)
                {
                    let mapped_edge = graph
                        .edges
                        .get(mapping.graph_edge.0)
                        .ok_or(FaceFragmentLineageError::InvalidInput)?;
                    let boundary_graph_parameter = mapping
                        .graph_parameter_from_brep(boundary_parameter)
                        .ok_or(FaceFragmentLineageError::InvalidInput)?;
                    let mapped_point = mapped_edge.curve.evaluate(boundary_graph_parameter);
                    let mapped_budget = accumulated_tolerance_budget(
                        0.0,
                        options.geometric_tolerance,
                        mapped_point,
                        source_point,
                    )
                    .ok_or(FaceFragmentLineageError::InvalidInput)?;
                    if (mapped_point - source_point).length() > mapped_budget {
                        return Err(FaceFragmentLineageError::BoundaryResidual);
                    }
                    let _ = add_interior_cut(
                        graph,
                        mapping.graph_edge,
                        boundary_graph_parameter,
                        &mut cuts,
                    );
                }
            }
        }
    }
    if cuts.iter().all(Vec::is_empty) {
        let graph_edge = chain.ordered_edges[0].edge_id;
        let parent = graph
            .edges
            .get(graph_edge.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?
            .parent_edge;
        return Err(FaceFragmentLineageError::MissingBoundaryCut(Box::new(
            BoundaryCutDiagnostics {
                parent,
                graph_edge,
                boundary_count: boundaries.len(),
                candidate_count,
                residual_rejections,
                minimum_residual_bits: minimum_residual.map(|value| value.0.to_bits()),
                minimum_residual_budget_bits: minimum_residual.map(|value| value.1.to_bits()),
                minimum_residual_graph_edge: minimum_residual.map(|value| value.2),
                minimum_residual_boundary_edge: minimum_residual.map(|value| value.3),
                minimum_residual_graph_parameter_bits: minimum_residual
                    .map(|value| value.4.to_bits()),
                minimum_residual_boundary_parameter_bits: minimum_residual
                    .map(|value| value.5.to_bits()),
                endpoint_candidates,
                inside_samples: domain_samples.inside,
                boundary_samples: domain_samples.boundary,
                outside_samples: domain_samples.outside,
            },
        )));
    }
    rebuild_graph(graph, &mut cuts)
}

fn record_minimum_residual(
    current: &mut Option<(f32, f32, IntersectionEdgeId, EdgeId, f32, f32)>,
    residual: f32,
    budget: f32,
    graph_edge: IntersectionEdgeId,
    boundary_edge: EdgeId,
    graph_parameter: f32,
    boundary_parameter: f32,
) {
    if residual.is_finite() && current.is_none_or(|value| residual < value.0) {
        *current = Some((
            residual,
            budget,
            graph_edge,
            boundary_edge,
            graph_parameter,
            boundary_parameter,
        ));
    }
}

fn leaf_domains(
    topology: &BRepTopology,
    lineage: &FaceFragmentLineage,
    u_period: f32,
    options: IntersectionMaterializeOptions,
) -> Result<Vec<(rcmg_topo::FaceId, TessellatedParameterFace)>, FaceFragmentLineageError> {
    let domain_options = PCurveDomainOptions {
        tolerance: options.parameter_tolerance,
        max_depth: options.max_depth,
    };
    lineage
        .descendants()
        .iter()
        .copied()
        .map(|face| {
            ExactParameterFaceDomain::from_topology(topology, face)
                .and_then(|domain| domain.tessellate_periodic(domain_options, u_period))
                .map(|domain| (face, domain))
                .map_err(|error| FaceFragmentLineageError::ParameterDomain(face, error))
        })
        .collect()
}

#[derive(Debug, Default)]
struct DomainSampleDiagnostics {
    inside: usize,
    boundary: usize,
    outside: usize,
}

fn classify_interior_samples(
    graph_edge: &crate::ExactIntersectionEdge,
    pcurve: &ParametricCurve2D,
    range: (f32, f32),
    domains: &[(rcmg_topo::FaceId, TessellatedParameterFace)],
    boundaries: &[LeafBoundary],
    u_period: f32,
    diagnostics: &mut DomainSampleDiagnostics,
) -> Result<(), FaceFragmentLineageError> {
    for fraction in [0.211_324_87_f32, 0.5, 0.788_675_1] {
        let parameter = range.0 + (range.1 - range.0) * fraction;
        let uv = pcurve
            .evaluate(parameter)
            .map_err(|error| {
                FaceFragmentLineageError::BoundaryDomainSamplingDetailed(
                    alloc::boxed::Box::new(BoundaryDomainSamplingDiagnostics {
                        graph_edge: graph_edge.id,
                        parent_edge: graph_edge.parent_edge,
                        strand_id: graph_edge.strand_id,
                        source_name: graph_edge.source_name.clone(),
                        source_kind: ParametricCurve2DKind::of(pcurve),
                        source_range_bits: [range.0.to_bits(), range.1.to_bits()],
                        source_native_domain_bits: pcurve_native_domain(pcurve),
                        boundary_candidates: boundaries
                            .iter()
                            .map(|boundary| BoundaryPCurveCandidateDiagnostics {
                                leaf_face: boundary.leaf_face,
                                brep_edge: boundary.edge_id,
                                kind: ParametricCurve2DKind::of(&boundary.curve),
                                range_bits: [
                                    boundary.parameter_range.0.to_bits(),
                                    boundary.parameter_range.1.to_bits(),
                                ],
                                native_domain_bits: pcurve_native_domain(&boundary.curve),
                            })
                            .collect(),
                        period_bits: u_period.to_bits(),
                        stage: BoundaryIntersectionStage::DomainClassification,
                        parameter_bits: parameter.to_bits(),
                        error: PCurveDomainError::Curve {
                            parameter_bits: parameter.to_bits(),
                            native_range_bits: pcurve
                                .native_parameter_range()
                                .map(|range| [range.0.to_bits(), range.1.to_bits()]),
                            error,
                        },
                    }),
                )
            })?;
        let mut location = ParameterFaceLocation::Outside;
        for (_, domain) in domains {
            match domain.classify_periodic(uv, u_period) {
                ParameterFaceLocation::Inside => {
                    location = ParameterFaceLocation::Inside;
                    break;
                }
                ParameterFaceLocation::Boundary => location = ParameterFaceLocation::Boundary,
                ParameterFaceLocation::Outside => {}
            }
        }
        match location {
            ParameterFaceLocation::Inside => diagnostics.inside += 1,
            ParameterFaceLocation::Boundary => diagnostics.boundary += 1,
            ParameterFaceLocation::Outside => diagnostics.outside += 1,
        }
    }
    Ok(())
}

fn leaf_boundaries(
    topology: &BRepTopology,
    lineage: &FaceFragmentLineage,
) -> Result<Vec<LeafBoundary>, FaceFragmentLineageError> {
    let mut result = Vec::new();
    for face_id in lineage.descendants() {
        let face = topology
            .faces
            .get(face_id.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            let loop_item = topology
                .loops
                .get(loop_id.0)
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            for (edge_index, occurrence) in loop_item.edges.iter().enumerate() {
                let pcurve = topology
                    .pcurve(*face_id, loop_id, edge_index)
                    .ok_or(FaceFragmentLineageError::MissingBoundaryPcurve(
                        occurrence.edge_id,
                    ))?;
                result.push(LeafBoundary {
                    leaf_face: *face_id,
                    edge_id: occurrence.edge_id,
                    curve: pcurve.curve.clone(),
                    parameter_range: pcurve.parameter_range,
                });
            }
        }
    }
    Ok(result)
}

pub(super) fn add_interior_cut(
    graph: &ExactIntersectionGraph,
    edge_id: IntersectionEdgeId,
    parameter: f32,
    cuts: &mut [Vec<f32>],
) -> bool {
    let edge = &graph.edges[edge_id.0];
    let point = edge.curve.evaluate(parameter);
    if same_graph_point(
        point,
        edge.curve.evaluate(edge.parameter_range.0),
        graph.tolerance,
    ) || same_graph_point(
        point,
        edge.curve.evaluate(edge.parameter_range.1),
        graph.tolerance,
    ) || cuts[edge_id.0]
        .iter()
        .any(|existing| same_graph_point(point, edge.curve.evaluate(*existing), graph.tolerance))
    {
        return false;
    }
    cuts[edge_id.0].push(parameter);
    true
}

pub(super) fn rebuild_graph(
    graph: &ExactIntersectionGraph,
    cuts: &mut [Vec<f32>],
) -> Result<ExactIntersectionGraph, FaceFragmentLineageError> {
    let mut result = ExactIntersectionGraph::new(graph.tolerance)
        .map_err(FaceFragmentLineageError::Graph)?;
    for edge in &graph.edges {
        let ascending = edge.parameter_range.1 >= edge.parameter_range.0;
        cuts[edge.id.0].sort_by(|first, second| {
            if ascending {
                first.total_cmp(second)
            } else {
                second.total_cmp(first)
            }
        });
        let mut parameters = Vec::with_capacity(cuts[edge.id.0].len() + 2);
        parameters.push(edge.parameter_range.0);
        parameters.extend(cuts[edge.id.0].iter().copied());
        parameters.push(edge.parameter_range.1);
        for range in parameters.windows(2) {
            if same_graph_point(
                edge.curve.evaluate(range[0]),
                edge.curve.evaluate(range[1]),
                graph.tolerance,
            ) || result.open_segment_would_collapse(&edge.curve, (range[0], range[1]))
            {
                continue;
            }
            result
                .add_segment_with_lineage(
                    edge.curve.clone(),
                    (range[0], range[1]),
                    edge.first_face,
                    edge.second_face,
                    edge.source_name.clone(),
                    edge.strand_id,
                    edge.parent_edge,
                )
                .map_err(|error| {
                    FaceFragmentLineageError::GraphRebuild(GraphRebuildDiagnostics::insertion(
                        edge,
                        (range[0], range[1]),
                        error,
                    ))
                })?;
        }
    }
    result.validate_detailed().map_err(|failure| {
        result
            .edges
            .get(failure.edge.0)
            .map_or(FaceFragmentLineageError::Graph(failure.error), |edge| {
                FaceFragmentLineageError::GraphRebuild(
                    GraphRebuildDiagnostics::final_validation(edge, failure.error),
                )
            })
    })?;
    Ok(result)
}

fn same_graph_point(first: XYZ<f32>, second: XYZ<f32>, tolerance: f32) -> bool {
    accumulated_tolerance_budget(0.0, tolerance, first, second)
        .is_some_and(|budget| (first - second).length() <= budget)
}

pub(super) fn remap_parameter(parameter: f32, source: (f32, f32), target: (f32, f32)) -> f32 {
    let fraction = (parameter - source.0) / (source.1 - source.0);
    target.0 + (target.1 - target.0) * fraction
}

fn map_intersection_error(
    error: BoundaryCurveIntersectionError,
    context: BoundaryIntersectionContext<'_>,
) -> FaceFragmentLineageError {
    match error {
        BoundaryCurveIntersectionError::Evaluation(failure) => {
            FaceFragmentLineageError::BoundaryIntersectionDetailed(context.diagnostic(failure))
        }
        BoundaryCurveIntersectionError::ComplexityLimit(limit) => {
            FaceFragmentLineageError::BoundaryIntersectionLimitDetailed(
                context.limit_diagnostic(limit),
            )
        }
    }
}
