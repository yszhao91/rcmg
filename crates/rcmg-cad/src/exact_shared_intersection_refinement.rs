//! 两操作数共享权威交线图的有界固定点细分。

use rcmg_topo::BRepTopology;

use crate::{
    ExactIntersectionGraph, FaceFragmentLineageError, IntersectionMaterializeOptions,
    IntersectionOperand, MaterializedOperandIntersections, OperandIntersectionMaterializeError,
    exact_intersection_graph::periodic_closed,
    exact_numeric_tolerance::accumulated_tolerance_budget,
    exact_operand_intersection_materialize::{
        OperandIntersectionPreparation, OwnedOperandIntersectionMaterializeAttempt,
        materialize_prepared_operand_intersections_owned, prepare_operand_intersections,
    },
};

const MIN_REFINEMENT_PASSES: usize = 32;
const MAX_REFINEMENT_PASSES: usize = 256;

/// 一个操作数在最终共享图上的已认证物化结果。
pub(crate) struct PreparedOperandIntersections {
    pub(crate) topology: BRepTopology,
    pub(crate) materialization: MaterializedOperandIntersections,
}

/// 固定点收敛后的权威图及两侧可直接消费的物化结果。
pub(crate) struct PreparedSharedIntersections {
    pub(crate) graph: ExactIntersectionGraph,
    pub(crate) target: PreparedOperandIntersections,
    pub(crate) tool: PreparedOperandIntersections,
}

/// 在临时拓扑上重放两操作数，直到它们共同接受同一份细分交线图。
pub fn refine_shared_intersection_graph(
    target: &BRepTopology,
    tool: &BRepTopology,
    source: &ExactIntersectionGraph,
    options: IntersectionMaterializeOptions,
) -> Result<ExactIntersectionGraph, OperandIntersectionMaterializeError> {
    prepare_shared_intersections(target, tool, source, options).map(|prepared| prepared.graph)
}

/// 在固定点最后一轮保留已物化候选，避免流水线随后重复同一工作。
pub(crate) fn prepare_shared_intersections(
    target: &BRepTopology,
    tool: &BRepTopology,
    source: &ExactIntersectionGraph,
    options: IntersectionMaterializeOptions,
) -> Result<PreparedSharedIntersections, OperandIntersectionMaterializeError> {
    let mut graph = canonicalize_graph(source)?;
    let pass_budget = graph
        .edges
        .len()
        .saturating_mul(4)
        .saturating_add(MIN_REFINEMENT_PASSES)
        .min(MAX_REFINEMENT_PASSES);
    'passes: for pass in 0..pass_budget {
        let order = refinement_order(target, tool);
        let mut target_ready = None;
        let mut tool_ready = None;
        let mut target_error = None;
        let mut tool_error = None;
        for side in order {
            let topology = side.topology(target, tool);
            let trace = RefinementAttemptTrace::start(pass, side.label(), graph.edges.len());
            let attempt = refine_operand(topology, &graph, side.operand(), options);
            trace.finish(refinement_edge_count(&attempt, graph.edges.len()));
            match attempt {
                Ok(OperandRefinement::Complete(prepared)) => match side {
                    RefinementSide::Target => target_ready = Some(prepared),
                    RefinementSide::Tool => tool_ready = Some(prepared),
                },
                Ok(OperandRefinement::RefinedGraph(refined)) => {
                    // 一侧已经改变权威图时，另一侧在旧图上的完整重放没有可消费价值。
                    graph = merge_progress(&graph, &[refined])?;
                    continue 'passes;
                }
                Err(error) => match side {
                    RefinementSide::Target => target_error = Some(error),
                    RefinementSide::Tool => tool_error = Some(error),
                },
            }
        }
        // 一侧在旧图上的失败可能由另一侧提出的细分解除；只有整轮没有图进展时
        // 才返回错误，并保持目标侧优先的确定性诊断顺序。
        if let Some(error) = target_error.or(tool_error) {
            return Err(error);
        }
        let target = target_ready.expect("双操作数细化调度必须访问目标侧");
        let tool = tool_ready.expect("双操作数细化调度必须访问工具侧");
        return Ok(PreparedSharedIntersections {
            graph,
            target: *target,
            tool: *tool,
        });
    }
    Err(OperandIntersectionMaterializeError::RefinementLimit)
}

enum OperandRefinement {
    Complete(Box<PreparedOperandIntersections>),
    RefinedGraph(ExactIntersectionGraph),
}

#[derive(Clone, Copy)]
enum RefinementSide {
    Target,
    Tool,
}

impl RefinementSide {
    fn topology<'a>(self, target: &'a BRepTopology, tool: &'a BRepTopology) -> &'a BRepTopology {
        match self {
            Self::Target => target,
            Self::Tool => tool,
        }
    }

    fn operand(self) -> IntersectionOperand {
        match self {
            Self::Target => IntersectionOperand::Target,
            Self::Tool => IntersectionOperand::Tool(0),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Target => "target",
            Self::Tool => "tool",
        }
    }
}

fn refinement_order(target: &BRepTopology, tool: &BRepTopology) -> [RefinementSide; 2] {
    let workload = |topology: &BRepTopology| {
        topology
            .faces
            .len()
            .saturating_add(topology.edges.len())
            .saturating_add(topology.vertices.len())
    };
    if workload(target) <= workload(tool) {
        [RefinementSide::Target, RefinementSide::Tool]
    } else {
        [RefinementSide::Tool, RefinementSide::Target]
    }
}

impl OperandRefinement {
    fn graph_edge_count(&self, complete_count: usize) -> usize {
        match self {
            Self::Complete(_) => complete_count,
            Self::RefinedGraph(graph) => graph.edges.len(),
        }
    }
}

fn refinement_edge_count(
    attempt: &Result<OperandRefinement, OperandIntersectionMaterializeError>,
    complete_count: usize,
) -> usize {
    attempt.as_ref().map_or(complete_count, |attempt| {
        attempt.graph_edge_count(complete_count)
    })
}

struct RefinementAttemptTrace {
    pass: usize,
    operand: &'static str,
    before: usize,
    #[cfg(feature = "std")]
    started: Option<std::time::Instant>,
}

impl RefinementAttemptTrace {
    fn start(pass: usize, operand: &'static str, before: usize) -> Self {
        #[cfg(feature = "std")]
        let started = crate::exact_boolean_trace::timing_enabled().then(|| {
            eprintln!("RCMG shared refinement pass {pass} {operand} start: graph_edges={before}");
            std::time::Instant::now()
        });
        Self {
            pass,
            operand,
            before,
            #[cfg(feature = "std")]
            started,
        }
    }

    fn finish(self, after: usize) {
        #[cfg(feature = "std")]
        if let Some(started) = self.started {
            eprintln!(
                "RCMG shared refinement pass {} {} end: graph_edges={}->{}, elapsed={:?}",
                self.pass,
                self.operand,
                self.before,
                after,
                started.elapsed(),
            );
        }
        #[cfg(not(feature = "std"))]
        let _ = after;
    }
}

fn refine_operand(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    operand: IntersectionOperand,
    options: IntersectionMaterializeOptions,
) -> Result<OperandRefinement, OperandIntersectionMaterializeError> {
    // 同一批级诊断区分准备与物化；不在曲线/点内增加计时或重复运算。
    let preparation_trace = crate::exact_boolean_trace::stage("shared-refinement-prepare");
    let prepared = match prepare_operand_intersections(topology, graph, operand, options, true)? {
        OperandIntersectionPreparation::RefinedGraph(refined) => {
            return Ok(OperandRefinement::RefinedGraph(refined));
        }
        OperandIntersectionPreparation::Prepared(prepared) => prepared,
    };
    drop(preparation_trace);
    let candidate = {
        let _trace = crate::exact_boolean_trace::stage("operand-topology-clone");
        topology.clone()
    };
    let _materialization_trace = crate::exact_boolean_trace::stage("shared-refinement-materialize");
    match materialize_prepared_operand_intersections_owned(
        candidate, graph, operand, options, true, prepared,
    )? {
        OwnedOperandIntersectionMaterializeAttempt::Complete {
            topology: candidate,
            materialization,
        } => Ok(OperandRefinement::Complete(Box::new(
            PreparedOperandIntersections {
                topology: *candidate,
                materialization,
            },
        ))),
        OwnedOperandIntersectionMaterializeAttempt::RefinedGraph(refined) => {
            Ok(OperandRefinement::RefinedGraph(refined))
        }
    }
}

fn require_progress(
    previous: &ExactIntersectionGraph,
    refined: ExactIntersectionGraph,
) -> Result<ExactIntersectionGraph, OperandIntersectionMaterializeError> {
    if refined == *previous {
        return Err(OperandIntersectionMaterializeError::NonProgressingRefinement);
    }
    Ok(refined)
}

fn merge_progress(
    previous: &ExactIntersectionGraph,
    refinements: &[ExactIntersectionGraph],
) -> Result<ExactIntersectionGraph, OperandIntersectionMaterializeError> {
    let refined =
        crate::exact_face_fragment_lineage::merge_graph_refinements(previous, refinements)
            .map_err(OperandIntersectionMaterializeError::Routing)?;
    require_progress(previous, refined)
}

/// 删除低于操作容差与坐标舍入累计预算的非周期伪边，并重建全部节点邻接。
fn canonicalize_graph(
    source: &ExactIntersectionGraph,
) -> Result<ExactIntersectionGraph, OperandIntersectionMaterializeError> {
    let mut result = ExactIntersectionGraph::new(source.tolerance).map_err(graph_error)?;
    for edge in &source.edges {
        let start = edge.curve.evaluate(edge.parameter_range.0);
        let end = edge.curve.evaluate(edge.parameter_range.1);
        let budget = accumulated_tolerance_budget(0.0, source.tolerance, start, end)
            .ok_or_else(|| graph_error(crate::IntersectionGraphError::InvalidSegment))?;
        let closed_periodic = edge.start == edge.end
            && periodic_closed(&edge.curve, edge.parameter_range, source.tolerance);
        if !closed_periodic && (end - start).length() <= budget {
            continue;
        }
        result
            .add_segment_with_lineage(
                edge.curve.clone(),
                edge.parameter_range,
                edge.first_face,
                edge.second_face,
                edge.source_name.clone(),
                edge.strand_id,
                edge.parent_edge,
            )
            .map_err(graph_error)?;
    }
    result.validate().map_err(graph_error)?;
    Ok(result)
}

fn graph_error(error: crate::IntersectionGraphError) -> OperandIntersectionMaterializeError {
    OperandIntersectionMaterializeError::Routing(FaceFragmentLineageError::Graph(error))
}
