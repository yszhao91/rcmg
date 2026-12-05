//! 两个已追加操作数之间按全局交线图 ID 焊接重复交边和端点。

mod edge_replacement;

extern crate alloc;

#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use core::fmt;
use rcmg_topo::{BRepTopology, EdgeId, PCurveError, VertexId, evaluate_curve};

use crate::{
    BRepAppendMap, ExactIntersectionEdge, ExactIntersectionGraph, ExactSurfaceParameterError,
    IntersectionEdgeId, IntersectionOperand, MaterializedIntersectionEdge,
    exact_numeric_tolerance::accumulated_tolerance_budget,
};
use edge_replacement::{EdgeReplacement, apply_edge_replacements};

mod model;
pub use model::*;
mod error_display;
mod mapping;
use mapping::*;
mod vertex_map;
use vertex_map::*;

/// 按全局交线图身份事务式焊接目标体和工具体的重复交边。
pub fn weld_materialized_intersections(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    target_append: &BRepAppendMap,
    tool_append: &BRepAppendMap,
    target_edges: &[MaterializedIntersectionEdge],
    tool_edges: &[MaterializedIntersectionEdge],
    tolerance: f32,
) -> Result<Vec<WeldedIntersectionEdge>, ExactIntersectionWeldError> {
    weld_materialized_intersections_with_exclusions(
        topology,
        graph,
        target_append,
        tool_append,
        target_edges,
        tool_edges,
        &[],
        &[],
        tolerance,
    )
}

/// 按操作数参数域排除证据焊接公共交线；无证据的缺失映射仍是硬错误。
#[allow(clippy::too_many_arguments)]
pub(crate) fn weld_materialized_intersections_with_exclusions(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    target_append: &BRepAppendMap,
    tool_append: &BRepAppendMap,
    target_edges: &[MaterializedIntersectionEdge],
    tool_edges: &[MaterializedIntersectionEdge],
    target_exclusions: &[crate::ExcludedOperandIntersectionEdge],
    tool_exclusions: &[crate::ExcludedOperandIntersectionEdge],
    tolerance: f32,
) -> Result<Vec<WeldedIntersectionEdge>, ExactIntersectionWeldError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactIntersectionWeldError::InvalidTolerance);
    }
    if let Err(error) = topology.validate() {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!("RCMG weld input topology validation failure: {error}");
        }
        return Err(ExactIntersectionWeldError::InvalidInputTopology);
    }
    if let Err(error) = graph.validate() {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!("RCMG weld input graph validation failure: {error}");
        }
        return Err(ExactIntersectionWeldError::InvalidInputGraph);
    }
    let mut candidate = topology.clone();
    let mut edge_replacements = Vec::<EdgeReplacement>::new();
    let mut vertex_replacements = Vec::<(VertexId, VertexId)>::new();
    let mut welded = Vec::with_capacity(graph.edges.len());
    for graph_edge in &graph.edges {
        let tool_operand = match (
            graph_edge.first_face.operand,
            graph_edge.second_face.operand,
        ) {
            (IntersectionOperand::Target, operand @ IntersectionOperand::Tool(_))
            | (operand @ IntersectionOperand::Tool(_), IntersectionOperand::Target) => operand,
            _ => {
                return Err(ExactIntersectionWeldError::InvalidOperandPair(
                    graph_edge.id,
                ));
            }
        };
        let target_mapping = unique_mapping_or_excluded(
            target_edges,
            target_exclusions,
            graph_edge.id,
            IntersectionOperand::Target,
        )?;
        let tool_mapping =
            unique_mapping_or_excluded(tool_edges, tool_exclusions, graph_edge.id, tool_operand)?;
        let (Some(target_mapping), Some(tool_mapping)) = (target_mapping, tool_mapping) else {
            continue;
        };
        let target_local = target_mapping.brep_edge;
        let tool_local = tool_mapping.brep_edge;
        let target_edge = *target_append
            .edges
            .get(target_local.0)
            .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
        let tool_edge = *tool_append
            .edges
            .get(tool_local.0)
            .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
        let target = candidate
            .edges
            .get(target_edge.0)
            .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?
            .clone();
        let tool = candidate
            .edges
            .get(tool_edge.0)
            .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?
            .clone();
        validate_mapping(
            &candidate,
            graph_edge,
            target_edge,
            target_mapping,
            tolerance,
        )?;
        validate_mapping(&candidate, graph_edge, tool_edge, tool_mapping, tolerance)?;
        let (target_start, target_end) = graph_order_vertices(&target, target_mapping)?;
        let (tool_start, tool_end) = graph_order_vertices(&tool, tool_mapping)?;
        add_vertex_replacement(
            &mut vertex_replacements,
            &candidate,
            tool_start,
            target_start,
            tolerance,
        )?;
        add_vertex_replacement(
            &mut vertex_replacements,
            &candidate,
            tool_end,
            target_end,
            tolerance,
        )?;
        edge_replacements.push(EdgeReplacement::compose(
            graph_edge,
            tool_edge,
            target_edge,
            target_mapping,
            tool_mapping,
            tolerance,
        )?);
        welded.push(WeldedIntersectionEdge {
            graph_edge: graph_edge.id,
            canonical_edge: target_edge,
            replaced_edge: tool_edge,
            canonical_start: target.start_vertex,
            canonical_end: target.end_vertex,
        });
    }
    apply_vertex_replacements(&mut candidate, &vertex_replacements, tolerance)?;
    apply_edge_replacements(&mut candidate, &edge_replacements, tolerance)?;
    if let Err(error) = candidate.validate() {
        if std::env::var_os("RCMG_TRACE_WELD_TOPOLOGY").is_some() {
            std::eprintln!("RCMG weld candidate validation failure: {error}");
        }
        return Err(ExactIntersectionWeldError::InvalidResultTopology);
    }
    *topology = candidate;
    Ok(welded)
}
