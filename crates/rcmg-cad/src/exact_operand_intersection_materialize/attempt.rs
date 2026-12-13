//! 单个操作数在共享交线图上的一次事务物化尝试。

mod diagnostics;
mod helpers;
mod preparation;

pub(crate) use preparation::{
    OperandIntersectionPreparation, PreparedOperandIntersectionMaterialize,
    prepare_operand_intersections,
};

use super::*;
use diagnostics::{boundary_reuse_error, trace_boundary_refinement_ranges};
use helpers::*;

/// 消费事务候选并尝试物化一个操作数；需要切边时丢弃候选，只返回新图。
pub(crate) fn attempt_materialize_operand_intersections_owned(
    candidate: BRepTopology,
    graph: &ExactIntersectionGraph,
    operand: IntersectionOperand,
    options: IntersectionMaterializeOptions,
    allow_boundary_reuse: bool,
) -> Result<OwnedOperandIntersectionMaterializeAttempt, OperandIntersectionMaterializeError> {
    match prepare_operand_intersections(&candidate, graph, operand, options, allow_boundary_reuse)?
    {
        OperandIntersectionPreparation::RefinedGraph(refined) => Ok(
            OwnedOperandIntersectionMaterializeAttempt::RefinedGraph(refined),
        ),
        OperandIntersectionPreparation::Prepared(prepared) => {
            materialize_prepared_operand_intersections_owned(
                candidate,
                graph,
                operand,
                options,
                allow_boundary_reuse,
                prepared,
            )
        }
    }
}

/// 消费已完成只读预检的工作集，执行唯一一次可提交或整体丢弃的拓扑事务。
pub(crate) fn materialize_prepared_operand_intersections_owned(
    mut candidate: BRepTopology,
    graph: &ExactIntersectionGraph,
    operand: IntersectionOperand,
    options: IntersectionMaterializeOptions,
    allow_boundary_reuse: bool,
    prepared: PreparedOperandIntersectionMaterialize,
) -> Result<OwnedOperandIntersectionMaterializeAttempt, OperandIntersectionMaterializeError> {
    let PreparedOperandIntersectionMaterialize {
        mut timing,
        chains,
        mut prearranged_reuse,
    } = prepared;
    if allow_boundary_reuse {
        timing.measure(OperandMaterializeStage::CommitBoundaryReuse, || {
            crate::exact_face_fragment_lineage::boundary_reuse::commit_prearranged_boundary_reuse(
                &mut candidate,
                graph,
                &mut prearranged_reuse,
                options.geometric_tolerance,
            )
        })
        .map_err(OperandIntersectionMaterializeError::Routing)?;
    }
    let mut lineages = source_lineages(&chains);
    let mut pending = chains;
    let mut records = Vec::with_capacity(pending.len());
    let mut mapping_registry = OperandMappingRegistry::with_planned(prearranged_reuse);
    let mut all_reused_edges = Vec::new();
    let mut excluded_edges = Vec::new();
    let mut boundary_reuse_context = BoundaryReuseContext::new();
    let mut requires_final_validation = false;
    let mut chain_index = 0_usize;
    while chain_index < pending.len() {
        let chain = pending[chain_index].clone();
        if allow_boundary_reuse {
            timing
                .measure(OperandMaterializeStage::RefreshPlans, || {
                    mapping_registry.refresh_plans(
                        &candidate,
                        graph,
                        &lineages,
                        options.geometric_tolerance,
                    )
                })
                .map_err(OperandIntersectionMaterializeError::Routing)?;
        }
        let lineage = lineages
            .iter_mut()
            .find(|lineage| lineage.source_face == chain.face)
            .ok_or(OperandIntersectionMaterializeError::MissingLineage(
                chain.face,
            ))?;
        let source_geometry = candidate
            .faces
            .get(chain.face.face_id.0)
            .ok_or(OperandIntersectionMaterializeError::UnsupportedSurface(
                chain.face.face_id,
            ))?
            .surface
            .clone();
        let parameterization = FaceParameterization::from_geometry(&source_geometry).ok_or(
            OperandIntersectionMaterializeError::UnsupportedSurface(chain.face.face_id),
        )?;
        let surface = parameterization.analytic_support();
        let mut overlap_diagnostic = None;
        if allow_boundary_reuse {
            let boundary_trace = MaterializeStageTrace::start(
                operand,
                chain_index,
                chain.face,
                chain.ordered_edges.len(),
                "boundary-reuse",
            );
            let boundary_resolution = timing.measure(OperandMaterializeStage::BoundaryReuse, || {
                crate::exact_face_fragment_lineage::boundary_reuse::resolve_boundary_reuse_cached(
                    lineage,
                    &mut candidate,
                    graph,
                    &chain,
                    parameterization,
                    mapping_registry.mappings_mut(),
                    options,
                    &mut boundary_reuse_context,
                )
            })
            .map_err(|error| boundary_reuse_error(error, graph, &chain, &source_geometry));
            drop(boundary_trace);
            match boundary_resolution? {
                BoundaryReuseResolution::RefinedGraph(refined) => {
                    trace_boundary_refinement_ranges(graph, &chain);
                    trace_refinement_request(
                        "boundary-reuse",
                        chain_index,
                        chain.face,
                        graph.edges.len(),
                        refined.edges.len(),
                    );
                    let refined = collect_following_boundary_refinements(
                        &mut candidate,
                        graph,
                        &pending,
                        chain_index,
                        &lineages,
                        mapping_registry.mappings(),
                        options,
                        refined,
                    )?;
                    return Ok(OwnedOperandIntersectionMaterializeAttempt::RefinedGraph(
                        refined,
                    ));
                }
                BoundaryReuseResolution::PartitionChain => {
                    replace_with_singletons(&mut pending, chain_index, graph, &chain)?;
                    continue;
                }
                BoundaryReuseResolution::Reused(reused) => {
                    if let Some(refined) =
                        crate::exact_face_fragment_lineage::refine_active_mappings(
                            &candidate,
                            graph,
                            mapping_registry.mappings(),
                            mapping_registry.active_mask(),
                        )
                        .map_err(OperandIntersectionMaterializeError::Routing)?
                    {
                        trace_refinement_request(
                            "reused-stale-mapping",
                            chain_index,
                            chain.face,
                            graph.edges.len(),
                            refined.edges.len(),
                        );
                        return Ok(OwnedOperandIntersectionMaterializeAttempt::RefinedGraph(
                            refined,
                        ));
                    }
                    let target_face = reused[0].leaf_face;
                    let edges = reused.clone();
                    mapping_registry.activate_unique(edges.iter().cloned());
                    mapping_views::extend_unique(&mut all_reused_edges, reused.iter().cloned());
                    records.push(MaterializedOperandFaceChain {
                        source_face: chain.face,
                        target_face,
                        kind: chain.kind,
                        result_faces: lineage.descendants().to_vec(),
                        edges,
                        reused_edges: reused,
                    });
                    chain_index += 1;
                    continue;
                }
                BoundaryReuseResolution::NoCertifiedOverlap(value) => {
                    overlap_diagnostic = Some(value);
                }
            }
        }
        let route_trace = MaterializeStageTrace::start(
            operand,
            chain_index,
            chain.face,
            chain.ordered_edges.len(),
            "route-chain",
        );
        let route_result = timing.measure(OperandMaterializeStage::RouteChain, || {
            lineage.route_chain_parameterized(&candidate, graph, &chain, parameterization, options)
        });
        drop(route_trace);
        let target_face = match route_result {
            Ok(face) => face,
            Err(FaceFragmentLineageError::OutsideDescendants) => {
                let local_chains = lineage
                    .partition_chain_by_descendant_parameterized(
                        &candidate,
                        graph,
                        &chain,
                        parameterization,
                        options,
                    )
                    .map_err(OperandIntersectionMaterializeError::Routing)?;
                record_outside_exclusions(&chain, &local_chains, &mut excluded_edges);
                if local_chains.is_empty() {
                    chain_index += 1;
                    continue;
                }
                pending.remove(chain_index);
                for (local_chain, _) in local_chains.into_iter().rev() {
                    pending.insert(chain_index, local_chain);
                }
                continue;
            }
            Err(FaceFragmentLineageError::CrossesDescendants) => {
                match lineage.refine_graph_for_chain_parameterized(
                    &candidate,
                    graph,
                    &chain,
                    parameterization,
                    mapping_registry.mappings(),
                    options,
                ) {
                    Ok(refined) => {
                        trace_refinement_request(
                            "cross-descendants",
                            chain_index,
                            chain.face,
                            graph.edges.len(),
                            refined.edges.len(),
                        );
                        return Ok(OwnedOperandIntersectionMaterializeAttempt::RefinedGraph(
                            refined,
                        ));
                    }
                    Err(FaceFragmentLineageError::MissingBoundaryCut(diagnostic)) => {
                        let unresolved_boundary =
                            |partitioned_chain_count, partition_graph_edge| {
                                overlap_diagnostic.clone().map_or_else(
                                    || {
                                        FaceFragmentLineageError::MissingBoundaryCut(
                                            diagnostic.clone(),
                                        )
                                    },
                                    |overlap| FaceFragmentLineageError::BoundaryRoutingUnresolved {
                                        cut: diagnostic.clone(),
                                        overlap,
                                        partitioned_chain_count,
                                        partition_graph_edge,
                                    },
                                )
                            };
                        let local_chains = match lineage
                            .partition_chain_by_descendant_parameterized(
                                &candidate,
                                graph,
                                &chain,
                                parameterization,
                                options,
                            ) {
                            Ok(chains) => chains,
                            Err(FaceFragmentLineageError::CrossesDescendants) => {
                                return Err(OperandIntersectionMaterializeError::Routing(
                                    unresolved_boundary(None, None),
                                ));
                            }
                            Err(FaceFragmentLineageError::PartitionEdgeCrossesDescendants(
                                edge,
                            )) => {
                                return Err(OperandIntersectionMaterializeError::Routing(
                                    unresolved_boundary(None, Some(edge)),
                                ));
                            }
                            Err(error) => {
                                return Err(OperandIntersectionMaterializeError::Routing(error));
                            }
                        };
                        let removed_outside =
                            record_outside_exclusions(&chain, &local_chains, &mut excluded_edges);
                        if local_chains.is_empty() {
                            chain_index += 1;
                            continue;
                        }
                        if local_chains.len() == 1 && !removed_outside {
                            return Err(OperandIntersectionMaterializeError::Routing(
                                unresolved_boundary(Some(local_chains.len()), None),
                            ));
                        }
                        pending.remove(chain_index);
                        for (local_chain, _) in local_chains.into_iter().rev() {
                            pending.insert(chain_index, local_chain);
                        }
                        continue;
                    }
                    Err(error) => {
                        return Err(OperandIntersectionMaterializeError::Routing(error));
                    }
                }
            }
            Err(error) => {
                if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
                    let edges = chain
                        .ordered_edges
                        .iter()
                        .map(|ordered| {
                            let edge = &graph.edges[ordered.edge_id.0];
                            (
                                edge.id,
                                edge.start,
                                edge.end,
                                edge.strand_id,
                                edge.parent_edge,
                                edge.first_face,
                                edge.second_face,
                                edge.parameter_range,
                                edge.curve.clone(),
                                edge.source_name.as_str(),
                            )
                        })
                        .collect::<Vec<_>>();
                    std::eprintln!(
                        "RCMG lineage routing failure: error={error:?}, source_face={:?}, chain_kind={:?}, source_surface={source_geometry:?}, edges={edges:?}",
                        chain.face,
                        chain.kind,
                    );
                }
                return Err(OperandIntersectionMaterializeError::Routing(error));
            }
        };
        let previous_face_count = candidate.faces.len();
        let materialize_error = |error| OperandIntersectionMaterializeError::MaterializeOnFace {
            source: chain.face,
            target: target_face,
            kind: chain.kind,
            error,
            overlap: overlap_diagnostic.clone(),
        };
        let materialize_trace = MaterializeStageTrace::start(
            operand,
            chain_index,
            chain.face,
            chain.ordered_edges.len(),
            "materialize-chain",
        );
        let mut joined_boundaries = false;
        let edges = match chain.kind {
            IntersectionComponentKind::ClosedLoop => {
                let periodic = match surface {
                    Some(surface) => crate::exact_periodic_intersection::materialize_ring(
                        &mut candidate,
                        graph,
                        &chain,
                        target_face,
                        surface,
                        options,
                    )
                    .map_err(materialize_error)?,
                    None => None,
                };
                match periodic {
                    Some(edges) => edges,
                    None => match try_materialize_closed_face_chain_on_face_auto_parameterized(
                        &mut candidate,
                        graph,
                        &chain,
                        target_face,
                        parameterization,
                        options,
                    )
                    .map_err(materialize_error)?
                    {
                        Some(split) => split.edges,
                        None => {
                            chain_index += 1;
                            continue;
                        }
                    },
                }
            }
            IntersectionComponentKind::OpenChain => {
                requires_final_validation = true;
                let change = materialize_open_face_chain_on_face_auto_parameterized_batch(
                    &mut candidate,
                    graph,
                    &chain,
                    target_face,
                    parameterization,
                    options,
                )
                .map_err(materialize_error)?;
                joined_boundaries = change.split.is_none();
                change.edges
            }
            _ => {
                return Err(OperandIntersectionMaterializeError::UnsupportedChain(
                    chain.face, chain.kind,
                ));
            }
        };
        drop(materialize_trace);
        let stale_trace = MaterializeStageTrace::start(
            operand,
            chain_index,
            chain.face,
            chain.ordered_edges.len(),
            "audit-stale-mappings",
        );
        let stale_refinement = timing
            .measure(OperandMaterializeStage::AuditMappings, || {
                crate::exact_face_fragment_lineage::refine_active_mappings(
                    &candidate,
                    graph,
                    mapping_registry.mappings(),
                    mapping_registry.active_mask(),
                )
            })
            .map_err(OperandIntersectionMaterializeError::Routing)?;
        drop(stale_trace);
        if let Some(refined) = stale_refinement {
            trace_refinement_request(
                "materialized-stale-mapping",
                chain_index,
                chain.face,
                graph.edges.len(),
                refined.edges.len(),
            );
            return Ok(OwnedOperandIntersectionMaterializeAttempt::RefinedGraph(
                refined,
            ));
        }
        let result_faces = if joined_boundaries {
            if candidate.faces.len() != previous_face_count {
                return Err(OperandIntersectionMaterializeError::InvalidSplitResult);
            }
            alloc::vec![target_face]
        } else {
            replacement_faces(target_face, previous_face_count, candidate.faces.len())?
        };
        // 边界分量连接未产生新面片，不能调用要求至少两个子面的分裂谱系接口。
        if !joined_boundaries {
            lineage
                .replace_descendant(target_face, &result_faces)
                .map_err(OperandIntersectionMaterializeError::Routing)?;
        }
        mapping_registry.append_active(edges.iter().cloned());
        records.push(MaterializedOperandFaceChain {
            source_face: chain.face,
            target_face,
            kind: chain.kind,
            result_faces,
            edges,
            reused_edges: Vec::new(),
        });
        chain_index += 1;
    }
    if requires_final_validation
        && timing
            .measure(OperandMaterializeStage::FinalValidation, || {
                candidate.validate()
            })
            .is_err()
    {
        return Err(OperandIntersectionMaterializeError::InvalidSplitResult);
    }
    let all_edges = mapping_registry.into_active();
    timing.measure(OperandMaterializeStage::SynchronizeMappings, || {
        mapping_views::synchronize(&mut records, &mut all_reused_edges, &all_edges);
    });
    Ok(OwnedOperandIntersectionMaterializeAttempt::Complete {
        topology: Box::new(candidate),
        materialization: MaterializedOperandIntersections {
            operand,
            chains: records,
            lineages,
            edges: all_edges,
            reused_edges: all_reused_edges,
            excluded_edges,
        },
    })
}
