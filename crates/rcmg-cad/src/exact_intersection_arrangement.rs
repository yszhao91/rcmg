//! 同一来源面内全部精确交线的参数域 arrangement 与权威图细分。

extern crate alloc;

mod sampling;
mod spatial_endpoint;

use alloc::vec::Vec;
use core::fmt;
use rcmg_topo::BRepTopology;

use crate::{
    ExactIntersectionGraph, ExactIntersectionTrimOptions, IntersectionEdgeId,
    IntersectionFaceRef, IntersectionGraphError, IntersectionOperand,
    exact_intersection_trim::FaceParameterization,
};

use sampling::{
    ArrangementSampleError, collect_sampled_pair_crossings, sample_face_curve,
};
use sampling::SampledEdge;

const MAX_SEGMENT_PAIR_TESTS: usize = 1_048_576;

/// 面参数域交线 arrangement 错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactIntersectionArrangementError {
    /// 输入图、拓扑或误差预算无效。
    InvalidInput,
    /// 来源面不存在或不是可投影的解析曲面。
    UnsupportedFace(IntersectionFaceRef),
    /// 交线无法投影到来源面参数域。
    Projection,
    /// 参数曲线在预算深度内不能达到误差要求。
    SubdivisionLimit,
    /// 面内候选线段对超过确定性上限。
    ComplexityLimit,
    /// arrangement 后的权威交线图无效。
    Graph(IntersectionGraphError),
}

impl fmt::Display for ExactIntersectionArrangementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("交线 arrangement 输入无效"),
            Self::UnsupportedFace(face) => {
                write!(formatter, "来源面 {face:?} 不支持参数域 arrangement")
            }
            Self::Projection => formatter.write_str("交线 arrangement 参数投影失败"),
            Self::SubdivisionLimit => formatter.write_str("交线 arrangement 参数细分达到上限"),
            Self::ComplexityLimit => formatter.write_str("交线 arrangement 候选线段对超过上限"),
            Self::Graph(error) => write!(formatter, "交线 arrangement 图重建失败: {error}"),
        }
    }
}

/// 在任一操作数的同一来源面内统一切分相交图边。
pub fn arrange_intersection_graph(
    graph: &ExactIntersectionGraph,
    target: &BRepTopology,
    tool: &BRepTopology,
    options: ExactIntersectionTrimOptions,
) -> Result<ExactIntersectionGraph, ExactIntersectionArrangementError> {
    validate(graph, target, tool, options)?;
    let mut groups = face_groups(graph);
    groups.sort_by_key(|group| face_key(group.0));
    let mut cuts = alloc::vec![Vec::<f32>::new(); graph.edges.len()];
    trace_graph_summary("input", graph, &groups);
    spatial_endpoint::collect_global_endpoint_cuts(graph, &mut cuts);
    trace_cut_summary("global-endpoints", &cuts);
    let mut pair_tests = 0_usize;
    for (face, edges) in groups {
        if edges.len() < 2 {
            continue;
        }
        let surface = face_surface(face, target, tool)?;
        collect_face_cuts(
            graph,
            &edges,
            surface,
            options,
            &mut cuts,
            &mut pair_tests,
        )?;
    }
    trace_cut_summary("face-crossings", &cuts);
    let result = rebuild_graph(graph, &mut cuts)?;
    let result_groups = face_groups(&result);
    trace_graph_summary("output", &result, &result_groups);
    Ok(result)
}

#[cfg(feature = "std")]
fn trace_graph_summary(
    phase: &str,
    graph: &ExactIntersectionGraph,
    groups: &[(IntersectionFaceRef, Vec<IntersectionEdgeId>)],
) {
    if !crate::exact_boolean_trace::timing_enabled() {
        return;
    }
    let mut kinds = [0_usize; 4];
    for edge in &graph.edges {
        let index = match edge.curve {
            crate::ExactIntersectionCurve3::Line(_) => 0,
            crate::ExactIntersectionCurve3::Circle(_) => 1,
            crate::ExactIntersectionCurve3::Ellipse(_) => 2,
            crate::ExactIntersectionCurve3::Spline(_) => 3,
        };
        kinds[index] += 1;
    }
    let maximum_group = groups.iter().map(|group| group.1.len()).max().unwrap_or(0);
    eprintln!(
        "RCMG arrangement {phase}: edges={}, line={}, circle={}, ellipse={}, spline={}, face_groups={}, max_group={maximum_group}",
        graph.edges.len(), kinds[0], kinds[1], kinds[2], kinds[3], groups.len(),
    );
}

#[cfg(not(feature = "std"))]
fn trace_graph_summary(
    _phase: &str,
    _graph: &ExactIntersectionGraph,
    _groups: &[(IntersectionFaceRef, Vec<IntersectionEdgeId>)],
) {
}

#[cfg(feature = "std")]
fn trace_cut_summary(phase: &str, cuts: &[Vec<f32>]) {
    if crate::exact_boolean_trace::timing_enabled() {
        let total = cuts.iter().map(Vec::len).sum::<usize>();
        let maximum = cuts.iter().map(Vec::len).max().unwrap_or(0);
        eprintln!(
            "RCMG arrangement cuts {phase}: total={total}, max_per_edge={maximum}"
        );
    }
}

#[cfg(not(feature = "std"))]
fn trace_cut_summary(_phase: &str, _cuts: &[Vec<f32>]) {}

fn validate(
    graph: &ExactIntersectionGraph,
    target: &BRepTopology,
    tool: &BRepTopology,
    options: ExactIntersectionTrimOptions,
) -> Result<(), ExactIntersectionArrangementError> {
    if graph.validate().is_err()
        || target.validate().is_err()
        || tool.validate().is_err()
        || !options.geometric_tolerance.is_finite()
        || options.geometric_tolerance <= 0.0
        || !options.parameter_tolerance.is_finite()
        || options.parameter_tolerance <= 0.0
        || !options.surface_tolerance.is_finite()
        || options.surface_tolerance <= 0.0
        || options.max_depth == 0
    {
        return Err(ExactIntersectionArrangementError::InvalidInput);
    }
    Ok(())
}

fn face_groups(graph: &ExactIntersectionGraph) -> Vec<(IntersectionFaceRef, Vec<IntersectionEdgeId>)> {
    let mut groups = Vec::<(IntersectionFaceRef, Vec<IntersectionEdgeId>)>::new();
    for edge in &graph.edges {
        for face in [edge.first_face, edge.second_face] {
            if let Some(group) = groups.iter_mut().find(|group| group.0 == face) {
                group.1.push(edge.id);
            } else {
                groups.push((face, alloc::vec![edge.id]));
            }
        }
    }
    groups
}

fn face_key(face: IntersectionFaceRef) -> (u8, usize, usize) {
    match face.operand {
        IntersectionOperand::Target => (0, 0, face.face_id.0),
        IntersectionOperand::Tool(index) => (1, index, face.face_id.0),
    }
}

fn face_surface<'a>(
    face: IntersectionFaceRef,
    target: &'a BRepTopology,
    tool: &'a BRepTopology,
) -> Result<FaceParameterization<'a>, ExactIntersectionArrangementError> {
    let topology = match face.operand {
        IntersectionOperand::Target => target,
        IntersectionOperand::Tool(0) => tool,
        IntersectionOperand::Tool(_) => {
            return Err(ExactIntersectionArrangementError::UnsupportedFace(face));
        }
    };
    topology
        .faces
        .get(face.face_id.0)
        .and_then(|item| FaceParameterization::from_geometry(&item.surface))
        .ok_or(ExactIntersectionArrangementError::UnsupportedFace(face))
}

fn collect_face_cuts(
    graph: &ExactIntersectionGraph,
    edges: &[IntersectionEdgeId],
    surface: FaceParameterization<'_>,
    options: ExactIntersectionTrimOptions,
    cuts: &mut [Vec<f32>],
    pair_tests: &mut usize,
) -> Result<(), ExactIntersectionArrangementError> {
    let samples = edges
        .iter()
        .map(|edge| sample_face_curve(&graph.edges[edge.0], surface, options))
        .collect::<Result<Vec<_>, _>>()
        .map_err(map_sample_error)?;
    for (first_index, second_index) in
        spatial_endpoint::candidate_edge_pairs(graph, edges, options.geometric_tolerance)
    {
        let first = edges[first_index];
        let second = edges[second_index];
        let crossings = collect_sampled_pair_crossings(
            SampledEdge {
                edge: &graph.edges[first.0],
                samples: &samples[first_index],
            },
            SampledEdge {
                edge: &graph.edges[second.0],
                samples: &samples[second_index],
            },
            surface,
            options,
            pair_tests,
            MAX_SEGMENT_PAIR_TESTS,
        )
        .map_err(map_sample_error)?;
        for (first_parameter, second_parameter) in crossings {
            add_interior_cut(graph, first, first_parameter, &mut cuts[first.0]);
            add_interior_cut(graph, second, second_parameter, &mut cuts[second.0]);
        }
    }
    Ok(())
}

fn add_interior_cut(
    graph: &ExactIntersectionGraph,
    edge_id: IntersectionEdgeId,
    parameter: f32,
    cuts: &mut Vec<f32>,
) {
    let edge = &graph.edges[edge_id.0];
    let point = edge.curve.evaluate(parameter);
    let start = edge.curve.evaluate(edge.parameter_range.0);
    let end = edge.curve.evaluate(edge.parameter_range.1);
    if (point - start).length() <= graph.tolerance || (point - end).length() <= graph.tolerance {
        return;
    }
    if cuts.iter().any(|existing| {
        (edge.curve.evaluate(*existing) - point).length() <= graph.tolerance
    }) {
        return;
    }
    cuts.push(parameter);
}

fn rebuild_graph(
    source: &ExactIntersectionGraph,
    cuts: &mut [Vec<f32>],
) -> Result<ExactIntersectionGraph, ExactIntersectionArrangementError> {
    let mut result = ExactIntersectionGraph::new(source.tolerance)
        .map_err(ExactIntersectionArrangementError::Graph)?;
    for edge in &source.edges {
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
            let parameter_range = (range[0], range[1]);
            let is_closed = edge.curve.closes_parameter_range(parameter_range);
            if !is_closed
                && ((edge.curve.evaluate(range[1]) - edge.curve.evaluate(range[0])).length()
                    <= source.tolerance
                    || result.open_segment_would_collapse(&edge.curve, parameter_range))
            {
                continue;
            }
            result
                .add_segment_with_lineage(
                    edge.curve.clone(),
                    parameter_range,
                    edge.first_face,
                    edge.second_face,
                    edge.source_name.clone(),
                    edge.strand_id,
                    edge.parent_edge,
                )
                .map_err(ExactIntersectionArrangementError::Graph)?;
        }
    }
    result
        .validate()
        .map_err(ExactIntersectionArrangementError::Graph)?;
    Ok(result)
}

fn map_sample_error(error: ArrangementSampleError) -> ExactIntersectionArrangementError {
    match error {
        ArrangementSampleError::Projection => ExactIntersectionArrangementError::Projection,
        ArrangementSampleError::SubdivisionLimit => {
            ExactIntersectionArrangementError::SubdivisionLimit
        }
        ArrangementSampleError::ComplexityLimit => {
            ExactIntersectionArrangementError::ComplexityLimit
        }
    }
}

#[cfg(test)]
mod tests;
