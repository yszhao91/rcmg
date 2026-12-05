//! 原焊接的映射认证与端点参数关系；没有第二套身份模型。
use super::*;

pub(super) fn unique_mapping_or_excluded<'a>(
    mappings: &'a [MaterializedIntersectionEdge],
    exclusions: &[crate::ExcludedOperandIntersectionEdge],
    graph_edge: IntersectionEdgeId,
    expected_operand: IntersectionOperand,
) -> Result<Option<&'a MaterializedIntersectionEdge>, ExactIntersectionWeldError> {
    let values = mappings
        .iter()
        .filter(|mapping| mapping.graph_edge == graph_edge)
        .collect::<Vec<_>>();
    match values.as_slice() {
        [mapping] => Ok(Some(*mapping)),
        [] if exclusions.iter().any(|exclusion| {
            exclusion.graph_edge == graph_edge && exclusion.source_face.operand == expected_operand
        }) =>
        {
            Ok(None)
        }
        _ => Err(ExactIntersectionWeldError::MissingOrDuplicateMapping(
            graph_edge,
        )),
    }
}

pub(super) fn validate_mapping(
    topology: &BRepTopology,
    graph_edge: &ExactIntersectionEdge,
    edge_id: EdgeId,
    mapping: &MaterializedIntersectionEdge,
    tolerance: f32,
) -> Result<(), ExactIntersectionWeldError> {
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
    if mapping.graph_edge != graph_edge.id
        || mapping.parent_edge != graph_edge.parent_edge
        || mapping.strand_id != graph_edge.strand_id
        || mapping.first_face != graph_edge.first_face
        || mapping.second_face != graph_edge.second_face
        || mapping.operand != mapping.source_face.operand
        || (mapping.source_face != graph_edge.first_face
            && mapping.source_face != graph_edge.second_face)
    {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::MappingIdentity,
        ));
    }
    if !same_range(
        mapping.graph_subrange,
        graph_edge.parameter_range,
        tolerance,
    ) {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::GraphParameterRange {
                mapped: range_bits(mapping.graph_subrange),
                expected: range_bits(graph_edge.parameter_range),
            },
        ));
    }
    if !same_range(mapping.brep_subrange, edge.parameter_range, tolerance) {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::BrepParameterRange {
                mapped: range_bits(mapping.brep_subrange),
                expected: range_bits(edge.parameter_range),
            },
        ));
    }
    for fraction in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
        let graph_parameter = lerp(mapping.graph_subrange, fraction);
        let brep_parameter = mapping.brep_parameter_from_graph(graph_parameter).ok_or(
            ExactIntersectionWeldError::InvalidMappingParameter {
                graph_edge: graph_edge.id,
                brep_edge: edge_id,
                stage: ExactIntersectionWeldMappingStage::GeometrySample,
                parameter_bits: graph_parameter.to_bits(),
                mapping_range_bits: range_bits(mapping.graph_subrange),
            },
        )?;
        let graph_point = graph_edge.curve.evaluate(graph_parameter);
        let brep_point = evaluate_curve(&edge.curve, brep_parameter);
        let residual = (graph_point - brep_point).length();
        let sample_tolerance =
            accumulated_tolerance_budget(0.0, tolerance, graph_point, brep_point)
                .ok_or(ExactIntersectionWeldError::InvalidInput)?;
        if residual > sample_tolerance {
            #[cfg(feature = "std")]
            if crate::exact_boolean_trace::enabled() {
                let graph_kind = match graph_edge.curve {
                    crate::ExactIntersectionCurve3::Line(_) => "line",
                    crate::ExactIntersectionCurve3::Circle(_) => "circle",
                    crate::ExactIntersectionCurve3::Ellipse(_) => "ellipse",
                    crate::ExactIntersectionCurve3::Spline(_) => "spline",
                };
                eprintln!(
                    "RCMG weld curve mismatch: graph_edge={:?}, graph_kind={graph_kind}, graph_range={:?}, brep_kind={:?}, brep_range={:?}, reversed={}, fraction={fraction:?}, graph_parameter={graph_parameter:?}, brep_parameter={brep_parameter:?}, graph_point={graph_point:?}, brep_point={brep_point:?}, residual={residual:?}, tolerance={sample_tolerance:?}",
                    graph_edge.id,
                    mapping.graph_subrange,
                    rcmg_topo::diagnostics::curve_kind(&edge.curve),
                    mapping.brep_subrange,
                    mapping.reversed,
                );
            }
            return Err(inconsistent(
                mapping,
                ExactIntersectionWeldGeometryMismatch::CurveSample {
                    fraction_bits: fraction.to_bits(),
                    residual_bits: residual.to_bits(),
                    tolerance_bits: sample_tolerance.to_bits(),
                },
            ));
        }
    }
    let (start_vertex, end_vertex) = graph_order_vertices(edge, mapping)?;
    let start = &topology.vertices[start_vertex.0];
    let end = &topology.vertices[end_vertex.0];
    let graph_start = graph_edge.curve.evaluate(mapping.graph_subrange.0);
    let graph_end = graph_edge.curve.evaluate(mapping.graph_subrange.1);
    let start_residual = (start.point - graph_start).length();
    let start_tolerance = accumulated_tolerance_budget(
        0.0,
        tolerance.max(start.tolerance),
        start.point,
        graph_start,
    )
    .ok_or(ExactIntersectionWeldError::InvalidInput)?;
    if start_residual > start_tolerance {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::StartVertex {
                residual_bits: start_residual.to_bits(),
                tolerance_bits: start_tolerance.to_bits(),
            },
        ));
    }
    let end_residual = (end.point - graph_end).length();
    let end_tolerance =
        accumulated_tolerance_budget(0.0, tolerance.max(end.tolerance), end.point, graph_end)
            .ok_or(ExactIntersectionWeldError::InvalidInput)?;
    if end_residual > end_tolerance {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::EndVertex {
                residual_bits: end_residual.to_bits(),
                tolerance_bits: end_tolerance.to_bits(),
            },
        ));
    }
    Ok(())
}

pub(super) fn graph_order_vertices(
    edge: &rcmg_topo::BRepEdge,
    mapping: &MaterializedIntersectionEdge,
) -> Result<(VertexId, VertexId), ExactIntersectionWeldError> {
    let start_stage = ExactIntersectionWeldMappingStage::StartEndpoint;
    let end_stage = ExactIntersectionWeldMappingStage::EndEndpoint;
    let start_parameter = mapping
        .brep_parameter_from_graph(mapping.graph_subrange.0)
        .ok_or(ExactIntersectionWeldError::InvalidMappingParameter {
            graph_edge: mapping.graph_edge,
            brep_edge: mapping.brep_edge,
            stage: start_stage,
            parameter_bits: mapping.graph_subrange.0.to_bits(),
            mapping_range_bits: range_bits(mapping.graph_subrange),
        })?;
    let end_parameter = mapping
        .brep_parameter_from_graph(mapping.graph_subrange.1)
        .ok_or(ExactIntersectionWeldError::InvalidMappingParameter {
            graph_edge: mapping.graph_edge,
            brep_edge: mapping.brep_edge,
            stage: end_stage,
            parameter_bits: mapping.graph_subrange.1.to_bits(),
            mapping_range_bits: range_bits(mapping.graph_subrange),
        })?;
    Ok((
        vertex_for_parameter(edge, mapping, start_parameter, start_stage)?,
        vertex_for_parameter(edge, mapping, end_parameter, end_stage)?,
    ))
}

pub(super) fn vertex_for_parameter(
    edge: &rcmg_topo::BRepEdge,
    mapping: &MaterializedIntersectionEdge,
    parameter: f32,
    stage: ExactIntersectionWeldMappingStage,
) -> Result<VertexId, ExactIntersectionWeldError> {
    if !parameter.is_finite()
        || !edge.parameter_range.0.is_finite()
        || !edge.parameter_range.1.is_finite()
    {
        return Err(ExactIntersectionWeldError::InvalidMappingParameter {
            graph_edge: mapping.graph_edge,
            brep_edge: mapping.brep_edge,
            stage,
            parameter_bits: parameter.to_bits(),
            mapping_range_bits: range_bits(mapping.graph_subrange),
        });
    }
    let start_distance = (parameter - edge.parameter_range.0).abs();
    let end_distance = (parameter - edge.parameter_range.1).abs();
    let scale = parameter
        .abs()
        .max(edge.parameter_range.0.abs())
        .max(edge.parameter_range.1.abs())
        .max(1.0);
    let slack = f32::EPSILON * scale * 16.0;
    if start_distance <= end_distance && start_distance <= slack {
        Ok(edge.start_vertex)
    } else if end_distance <= slack {
        Ok(edge.end_vertex)
    } else {
        Err(ExactIntersectionWeldError::MappingParameterNotEndpoint {
            graph_edge: mapping.graph_edge,
            brep_edge: mapping.brep_edge,
            parameter_bits: parameter.to_bits(),
            edge_range_bits: range_bits(edge.parameter_range),
        })
    }
}

pub(super) fn same_range(first: (f32, f32), second: (f32, f32), tolerance: f32) -> bool {
    (first.0 - second.0).abs() <= tolerance && (first.1 - second.1).abs() <= tolerance
}

pub(super) fn range_bits(range: (f32, f32)) -> [u32; 2] {
    [range.0.to_bits(), range.1.to_bits()]
}

pub(super) fn inconsistent(
    mapping: &MaterializedIntersectionEdge,
    mismatch: ExactIntersectionWeldGeometryMismatch,
) -> ExactIntersectionWeldError {
    ExactIntersectionWeldError::InconsistentGeometry {
        graph_edge: mapping.graph_edge,
        brep_edge: mapping.brep_edge,
        operand: mapping.operand,
        mismatch,
    }
}

pub(super) fn lerp(range: (f32, f32), fraction: f32) -> f32 {
    range.0 + (range.1 - range.0) * fraction
}
