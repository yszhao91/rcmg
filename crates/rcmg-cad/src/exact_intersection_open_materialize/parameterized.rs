//! 强类型面参数化驱动的开放交线链最终实体化。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, EdgeProjectionOptions, FaceSplitOccurrence, OrientedEdge, PCurveDomainOptions,
    VertexId, anchor_face_boundary_point,
};

use super::{
    timing::{OpenMaterializeStage, OpenMaterializeTiming},
    tolerance::{BoundaryRecoveryContext, boundary_projection_options},
    validate_options,
};
use crate::{
    ExactIntersectionGraph, IntersectionComponentKind, IntersectionMaterializeError,
    IntersectionMaterializeOptions, MaterializedIntersectionEdge,
    exact_intersection_curve_brep::brep_curve,
    exact_intersection_pcurve::ProjectionEndpointAnchor,
    exact_intersection_trim::FaceParameterization,
    exact_open_loop_assignment::{
        ParameterizedOpenChainLoopAssignmentRequest,
        plan_open_chain_second_inner_loops_on_face_parameterized,
    },
};

#[derive(Clone, Copy)]
pub(super) enum OpenMaterializeMode<'a> {
    Atomic(Option<&'a [rcmg_topo::LoopId]>),
    Batch,
}

mod change;
pub(super) use change::OpenFaceChange;

pub(super) fn materialize_open_face_chain(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &crate::FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
    mode: OpenMaterializeMode<'_>,
) -> Result<OpenFaceChange, IntersectionMaterializeError> {
    let defer_topology_validation = matches!(mode, OpenMaterializeMode::Batch);
    let supplied_second_inner_loops = match mode {
        OpenMaterializeMode::Atomic(loops) => loops,
        OpenMaterializeMode::Batch => None,
    };
    validate_options(options)?;
    if chain.kind != IntersectionComponentKind::OpenChain {
        return Err(IntersectionMaterializeError::InvalidComponent);
    }
    let chain_start = chain
        .start_node
        .ok_or(IntersectionMaterializeError::InvalidComponent)?;
    let chain_end = chain
        .end_node
        .ok_or(IntersectionMaterializeError::InvalidComponent)?;
    let mut timing = OpenMaterializeTiming::start(target_face, chain.ordered_edges.len());
    let mut candidate = topology.clone();
    let base_projection_options = EdgeProjectionOptions {
        geometric_tolerance: options.geometric_tolerance,
        parameter_tolerance: options.parameter_tolerance,
        ..EdgeProjectionOptions::default()
    };
    let start_point = graph
        .nodes
        .get(chain_start.0)
        .ok_or(IntersectionMaterializeError::InvalidComponent)?
        .point;
    let end_point = graph
        .nodes
        .get(chain_end.0)
        .ok_or(IntersectionMaterializeError::InvalidComponent)?
        .point;
    let start_projection_options =
        timing.measure(OpenMaterializeStage::ProjectionOptions, || {
            boundary_projection_options(
                &candidate,
                BoundaryRecoveryContext {
                    source_face: chain.face,
                    target_face,
                    node: chain_start,
                    endpoint: crate::OpenChainEndpoint::Start,
                    surface,
                    inward_points: endpoint_inward_points(graph, &chain.ordered_edges[0], true)?,
                },
                start_point,
                graph.tolerance,
                options,
                base_projection_options,
            )
        })?;
    let end_projection_options = timing.measure(OpenMaterializeStage::ProjectionOptions, || {
        boundary_projection_options(
            &candidate,
            BoundaryRecoveryContext {
                source_face: chain.face,
                target_face,
                node: chain_end,
                endpoint: crate::OpenChainEndpoint::End,
                surface,
                inward_points: endpoint_inward_points(
                    graph,
                    chain
                        .ordered_edges
                        .last()
                        .ok_or(IntersectionMaterializeError::InvalidComponent)?,
                    false,
                )?,
            },
            end_point,
            graph.tolerance,
            options,
            base_projection_options,
        )
    })?;
    let mut start_anchor = timing.measure(OpenMaterializeStage::BoundaryAnchor, || {
        let anchor = if defer_topology_validation {
            rcmg_topo::anchor_face_boundary_point_in_place(
                &mut candidate,
                target_face,
                start_point,
                start_projection_options,
            )
        } else {
            anchor_face_boundary_point(
                &mut candidate,
                target_face,
                start_point,
                start_projection_options,
            )
        };
        anchor.map_err(IntersectionMaterializeError::BoundaryAnchor)
    })?;
    let mut end_anchor = timing.measure(OpenMaterializeStage::BoundaryAnchor, || {
        let anchor = if defer_topology_validation {
            rcmg_topo::anchor_face_boundary_point_in_place(
                &mut candidate,
                target_face,
                end_point,
                end_projection_options,
            )
        } else {
            anchor_face_boundary_point(
                &mut candidate,
                target_face,
                end_point,
                end_projection_options,
            )
        };
        anchor.map_err(IntersectionMaterializeError::BoundaryAnchor)
    })?;
    let start_recovery_distance = start_anchor.boundary.distance;
    start_anchor.boundary = timing.measure(OpenMaterializeStage::BoundaryRelocate, || {
        rcmg_topo::locate_face_boundary_point(
            &candidate,
            target_face,
            start_anchor.point,
            start_projection_options,
        )
        .map_err(IntersectionMaterializeError::BoundaryAnchor)
    })?;
    start_anchor.boundary.distance = start_recovery_distance;
    let end_recovery_distance = end_anchor.boundary.distance;
    end_anchor.boundary = timing.measure(OpenMaterializeStage::BoundaryRelocate, || {
        rcmg_topo::locate_face_boundary_point(
            &candidate,
            target_face,
            end_anchor.point,
            end_projection_options,
        )
        .map_err(IntersectionMaterializeError::BoundaryAnchor)
    })?;
    end_anchor.boundary.distance = end_recovery_distance;
    let start_uv = boundary_parameter(
        &candidate,
        target_face,
        start_anchor.boundary.loop_id,
        start_anchor.boundary.edge_index,
        start_anchor.boundary.parameter,
    )?;
    let end_uv = boundary_parameter(
        &candidate,
        target_face,
        end_anchor.boundary.loop_id,
        end_anchor.boundary.edge_index,
        end_anchor.boundary.parameter,
    )?;
    let outer_loop = candidate
        .faces
        .get(target_face.0)
        .ok_or(IntersectionMaterializeError::InvalidComponent)?
        .outer_loop;
    let joining = start_anchor.boundary.loop_id != end_anchor.boundary.loop_id;
    if (joining && !defer_topology_validation)
        || (!joining && start_anchor.boundary.loop_id != outer_loop)
    {
        return Err(IntersectionMaterializeError::UnsupportedBoundaryTopology);
    }
    let planned_inner_loops;
    let second_inner_loops = if joining {
        &[]
    } else if let Some(value) = supplied_second_inner_loops {
        value
    } else {
        planned_inner_loops = timing.measure(OpenMaterializeStage::LoopAssignment, || {
            plan_open_chain_second_inner_loops_on_face_parameterized(
                ParameterizedOpenChainLoopAssignmentRequest {
                    topology: &candidate,
                    graph,
                    chain,
                    target_face,
                    surface,
                    start_vertex: start_anchor.vertex_id,
                    end_vertex: end_anchor.vertex_id,
                    options,
                },
            )
            .map_err(IntersectionMaterializeError::LoopAssignment)
        })?;
        &planned_inner_loops
    };
    let mut occurrences = Vec::with_capacity(chain.ordered_edges.len());
    let mut mappings = Vec::with_capacity(chain.ordered_edges.len());
    let vertex_context = GraphVertexContext {
        graph,
        chain_start,
        chain_end,
        start_vertex: start_anchor.vertex_id,
        end_vertex: end_anchor.vertex_id,
        tolerance: start_projection_options
            .geometric_tolerance
            .max(end_projection_options.geometric_tolerance),
    };
    for ordered_edge in &chain.ordered_edges {
        let graph_edge = graph
            .edges
            .get(ordered_edge.edge_id.0)
            .ok_or(IntersectionMaterializeError::InvalidComponent)?;
        let (curve, range) = brep_curve(&graph_edge.curve, graph_edge.parameter_range)?;
        let start_vertex = graph_vertex(&mut candidate, graph_edge.start, &vertex_context)?;
        let end_vertex = graph_vertex(&mut candidate, graph_edge.end, &vertex_context)?;
        let edge_id = candidate.add_edge(start_vertex, end_vertex, curve, range);
        let start_point = candidate
            .vertices
            .get(start_vertex.0)
            .ok_or(IntersectionMaterializeError::InvalidComponent)?
            .point;
        let end_point = candidate
            .vertices
            .get(end_vertex.0)
            .ok_or(IntersectionMaterializeError::InvalidComponent)?
            .point;
        let pcurve =
            crate::exact_intersection_pcurve::projected_pcurve_with_endpoints_parameterized(
                &candidate.edges[edge_id.0].curve,
                range,
                surface,
                endpoint_anchor(
                    graph_edge.start,
                    start_point,
                    chain_start,
                    start_uv,
                    chain_end,
                    end_uv,
                ),
                endpoint_anchor(
                    graph_edge.end,
                    end_point,
                    chain_start,
                    start_uv,
                    chain_end,
                    end_uv,
                ),
                vertex_context.tolerance,
                options,
            )?;
        occurrences.push(FaceSplitOccurrence {
            edge: if ordered_edge.forward {
                OrientedEdge::forward(edge_id)
            } else {
                OrientedEdge::reversed(edge_id)
            },
            pcurve,
            parameter_range: range,
        });
        mappings.push(MaterializedIntersectionEdge::new(
            graph_edge,
            graph_edge.parameter_range,
            edge_id,
            range,
            false,
            chain.face,
            target_face,
        ));
    }
    if joining {
        rcmg_topo::join_brep_face_boundary_loops_in_place(
            &mut candidate,
            target_face,
            start_anchor.boundary.loop_id,
            end_anchor.boundary.loop_id,
            &occurrences,
            1_048_576,
        )
        .map_err(IntersectionMaterializeError::BoundaryJoin)?;
        *topology = candidate;
        return Ok(OpenFaceChange {
            split: None,
            edges: mappings,
            start_anchor,
            end_anchor,
        });
    }
    let split = timing.measure(OpenMaterializeStage::FaceSplit, || {
        let split = if defer_topology_validation {
            rcmg_topo::split_brep_face_by_open_chain_in_place(
                &mut candidate,
                target_face,
                &occurrences,
                second_inner_loops,
            )
        } else {
            rcmg_topo::split_brep_face_by_open_chain(
                &mut candidate,
                target_face,
                &occurrences,
                second_inner_loops,
            )
        };
        split.map_err(IntersectionMaterializeError::OpenFaceSplit)
    })?;
    timing.measure(OpenMaterializeStage::AreaValidation, || {
        validate_partition_area(&candidate, split, options)
    })?;
    *topology = candidate;
    Ok(OpenFaceChange {
        split: Some(split),
        edges: mappings,
        start_anchor,
        end_anchor,
    })
}

fn validate_partition_area(
    topology: &BRepTopology,
    split: rcmg_topo::OpenFaceSplitResult,
    options: IntersectionMaterializeOptions,
) -> Result<(), IntersectionMaterializeError> {
    let mut cache = crate::AnalyticFacePreparationCache::default();
    let domain_options = PCurveDomainOptions {
        tolerance: options.parameter_tolerance,
        max_depth: options.max_depth,
    };
    for face_id in [split.first_face, split.second_face] {
        let domain = cache
            .prepare_domain(topology, face_id, domain_options)
            .map_err(|error| IntersectionMaterializeError::OpenPartitionDomain {
                face: face_id,
                error,
            })?;
        if domain.interior_point().is_none()
            && crate::exact_face_probe::roundoff_degenerate_polygon(domain.outer_points())
        {
            return Err(IntersectionMaterializeError::DegenerateOpenPartition(
                face_id,
            ));
        }
    }
    Ok(())
}

fn endpoint_anchor(
    node: crate::IntersectionNodeId,
    point: XYZ<f32>,
    chain_start: crate::IntersectionNodeId,
    start_uv: [f32; 2],
    chain_end: crate::IntersectionNodeId,
    end_uv: [f32; 2],
) -> ProjectionEndpointAnchor {
    let surface_parameter = if node == chain_start {
        Some(start_uv)
    } else if node == chain_end {
        Some(end_uv)
    } else {
        None
    };
    ProjectionEndpointAnchor {
        point,
        surface_parameter,
    }
}

fn boundary_parameter(
    topology: &BRepTopology,
    face_id: rcmg_topo::FaceId,
    loop_id: rcmg_topo::LoopId,
    edge_index: usize,
    parameter: f32,
) -> Result<[f32; 2], IntersectionMaterializeError> {
    topology
        .pcurve(face_id, loop_id, edge_index)
        .ok_or(IntersectionMaterializeError::Projection)?
        .curve
        .evaluate(parameter)
        .map_err(|_| IntersectionMaterializeError::Projection)
}

fn endpoint_inward_points(
    graph: &ExactIntersectionGraph,
    ordered: &crate::OrientedIntersectionEdge,
    start: bool,
) -> Result<[XYZ<f32>; 3], IntersectionMaterializeError> {
    let edge = graph
        .edges
        .get(ordered.edge_id.0)
        .ok_or(IntersectionMaterializeError::InvalidComponent)?;
    let fractions = if start {
        [0.0_f32, 0.25, 0.5]
    } else {
        [1.0_f32, 0.75, 0.5]
    };
    Ok(fractions.map(|fraction| {
        let oriented = if ordered.forward {
            fraction
        } else {
            1.0 - fraction
        };
        let parameter =
            edge.parameter_range.0 + (edge.parameter_range.1 - edge.parameter_range.0) * oriented;
        edge.curve.evaluate(parameter)
    }))
}

#[derive(Clone, Copy)]
struct GraphVertexContext<'a> {
    graph: &'a ExactIntersectionGraph,
    chain_start: crate::IntersectionNodeId,
    chain_end: crate::IntersectionNodeId,
    start_vertex: VertexId,
    end_vertex: VertexId,
    tolerance: f32,
}

fn graph_vertex(
    topology: &mut BRepTopology,
    node_id: crate::IntersectionNodeId,
    context: &GraphVertexContext<'_>,
) -> Result<VertexId, IntersectionMaterializeError> {
    let GraphVertexContext {
        graph,
        chain_start,
        chain_end,
        start_vertex,
        end_vertex,
        tolerance,
    } = *context;
    if node_id == chain_start {
        return Ok(start_vertex);
    }
    if node_id == chain_end {
        return Ok(end_vertex);
    }
    let point = graph
        .nodes
        .get(node_id.0)
        .ok_or(IntersectionMaterializeError::InvalidComponent)?
        .point;
    Ok(vertex(topology, point, tolerance))
}

fn vertex(topology: &mut BRepTopology, point: XYZ<f32>, tolerance: f32) -> VertexId {
    if let Some(vertex) = topology
        .vertices
        .iter()
        .find(|vertex| (vertex.point - point).length() <= tolerance)
    {
        vertex.id
    } else {
        let id = topology.add_vertex(point);
        topology.vertices[id.0].tolerance = tolerance;
        id
    }
}
