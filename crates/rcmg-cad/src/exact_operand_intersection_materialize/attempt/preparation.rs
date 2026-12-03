//! 操作数物化前的只读交线链与边界排列准备。

extern crate alloc;

mod boundary_only;

use alloc::vec::Vec;

use super::super::{
    ExactIntersectionGraph, FaceIntersectionChain, IntersectionComponentKind,
    IntersectionMaterializeOptions, IntersectionOperand, MaterializedIntersectionEdge,
    OperandBoundaryOverlapArrangement, OperandIntersectionMaterializeError,
    OperandMaterializeStage, OperandMaterializeTiming, extract_operand_face_chains,
};
use super::diagnostics::{boundary_overlap_arrangement_error, trace_unsupported_chain};
use super::helpers::trace_refinement_request;
use rcmg_topo::BRepTopology;

/// 只读准备阶段的结果；只有 `Prepared` 分支才允许创建事务拓扑副本。
pub(crate) enum OperandIntersectionPreparation {
    RefinedGraph(ExactIntersectionGraph),
    Prepared(PreparedOperandIntersectionMaterialize),
}

/// 已完成链提取和边界预排列、可直接进入事务提交的工作集。
pub(crate) struct PreparedOperandIntersectionMaterialize {
    pub(super) timing: OperandMaterializeTiming,
    pub(super) chains: Vec<FaceIntersectionChain>,
    pub(super) prearranged_reuse: Vec<MaterializedIntersectionEdge>,
}

/// 在不可变原拓扑上完成所有可能要求权威图细化的前置工作。
pub(crate) fn prepare_operand_intersections(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    operand: IntersectionOperand,
    options: IntersectionMaterializeOptions,
    allow_boundary_reuse: bool,
) -> Result<OperandIntersectionPreparation, OperandIntersectionMaterializeError> {
    let mut timing = OperandMaterializeTiming::start(operand, graph.edges.len());
    let extracted = timing.measure(OperandMaterializeStage::ChainExtraction, || {
        extract_operand_face_chains(graph, operand)
    });
    let chains = match extracted {
        Ok(chains) => chains,
        Err(error) => {
            // 已存在的完整边界不需要猜测其交线切向配对；每份图谱系仍独立消费。
            if allow_boundary_reuse
                && error == crate::FaceIntersectionChainError::InvalidEdgeSet
                && let Some((chains, prearranged_reuse)) = timing
                    .measure(OperandMaterializeStage::BoundaryArrangement, || {
                        boundary_only::prepare(topology, graph, operand, options)
                    })
            {
                return Ok(OperandIntersectionPreparation::Prepared(
                    PreparedOperandIntersectionMaterialize {
                        timing,
                        chains,
                        prearranged_reuse,
                    },
                ));
            }
            return Err(OperandIntersectionMaterializeError::ChainExtraction(error));
        }
    };
    for chain in &chains {
        if !matches!(
            chain.kind,
            IntersectionComponentKind::ClosedLoop | IntersectionComponentKind::OpenChain
        ) {
            trace_unsupported_chain(graph, chain);
            return Err(OperandIntersectionMaterializeError::UnsupportedChain(
                chain.face, chain.kind,
            ));
        }
    }
    let prearranged_reuse = if allow_boundary_reuse {
        match timing
            .measure(OperandMaterializeStage::BoundaryArrangement, || {
                crate::exact_face_fragment_lineage::boundary_reuse::arrange_operand_boundary_overlaps(
                    topology, graph, &chains, options,
                )
            })
            .map_err(|error| {
                boundary_overlap_arrangement_error(
                    operand,
                    error,
                    chains.len(),
                    graph.edges.len(),
                )
            })?
        {
            OperandBoundaryOverlapArrangement::RefinedGraph(refined) => {
                trace_refinement_request(
                    "boundary-overlap-arrangement",
                    0,
                    chains[0].face,
                    graph.edges.len(),
                    refined.edges.len(),
                );
                return Ok(OperandIntersectionPreparation::RefinedGraph(refined));
            }
            OperandBoundaryOverlapArrangement::Prepared(records) => records,
        }
    } else {
        Vec::new()
    };
    Ok(OperandIntersectionPreparation::Prepared(
        PreparedOperandIntersectionMaterialize {
            timing,
            chains,
            prearranged_reuse,
        },
    ))
}
