//! 已焊接重复边的拓扑替换与 p-curve 分段重参数化。

#[cfg(test)]
mod tests;

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, EdgeId, EdgeOrientation};

use super::{
    ExactIntersectionWeldError, ExactIntersectionWeldMappingStage, PCurveWeldFailure,
    PCurveWeldStage,
};
use crate::{
    ExactIntersectionEdge, IntersectionEdgeId, MaterializedIntersectionEdge,
    exact_intersection_trim::FaceParameterization,
    exact_numeric_tolerance::accumulated_tolerance_budget,
    exact_planar_pcurve::endpoint_anchor::anchor_parameter_endpoints,
};

#[derive(Debug, Clone)]
pub(super) struct EdgeReplacement {
    graph_edge: IntersectionEdgeId,
    source: EdgeId,
    target: EdgeId,
    parameter_correspondence: Vec<(f32, f32)>,
}

impl EdgeReplacement {
    pub(super) fn compose(
        graph_edge: &ExactIntersectionEdge,
        source: EdgeId,
        target: EdgeId,
        target_mapping: &MaterializedIntersectionEdge,
        source_mapping: &MaterializedIntersectionEdge,
        tolerance: f32,
    ) -> Result<Self, ExactIntersectionWeldError> {
        let mut graph_parameters = target_mapping.graph_parameter_breakpoints();
        graph_parameters.extend(source_mapping.graph_parameter_breakpoints());
        graph_parameters.sort_by(f32::total_cmp);
        graph_parameters.dedup_by(|left, right| left.to_bits() == right.to_bits());
        if target_mapping.graph_subrange.0 > target_mapping.graph_subrange.1 {
            graph_parameters.reverse();
        }
        let mut parameter_correspondence = Vec::with_capacity(graph_parameters.len());
        for graph_parameter in graph_parameters {
            let target_parameter = mapped_brep_parameter(
                graph_edge,
                target_mapping,
                graph_parameter,
                target,
                ExactIntersectionWeldMappingStage::ReplacementTarget,
                tolerance,
            )?;
            let source_parameter = mapped_brep_parameter(
                graph_edge,
                source_mapping,
                graph_parameter,
                source,
                ExactIntersectionWeldMappingStage::ReplacementSource,
                tolerance,
            )?;
            push_representable_pair(
                &mut parameter_correspondence,
                (target_parameter, source_parameter),
            );
        }
        if parameter_correspondence.len() < 2 {
            return Err(
                ExactIntersectionWeldError::InsufficientParameterCorrespondence {
                    graph_edge: graph_edge.id,
                    source,
                    target,
                },
            );
        }
        Ok(Self {
            graph_edge: graph_edge.id,
            source,
            target,
            parameter_correspondence,
        })
    }

    fn reverses_orientation(&self) -> bool {
        let first = self.parameter_correspondence[0];
        let last = self.parameter_correspondence[self.parameter_correspondence.len() - 1];
        (first.0 - last.0).is_sign_negative() != (first.1 - last.1).is_sign_negative()
    }
}

fn mapped_brep_parameter(
    graph_edge: &ExactIntersectionEdge,
    mapping: &MaterializedIntersectionEdge,
    graph_parameter: f32,
    brep_edge: EdgeId,
    stage: ExactIntersectionWeldMappingStage,
    tolerance: f32,
) -> Result<f32, ExactIntersectionWeldError> {
    if let Some(parameter) = mapping.brep_parameter_from_graph(graph_parameter) {
        return Ok(parameter);
    }
    let requested_point = graph_edge.curve.evaluate(graph_parameter);
    let mut endpoints = [mapping.graph_subrange.0, mapping.graph_subrange.1];
    endpoints.sort_by(|first, second| {
        let first_distance = (requested_point - graph_edge.curve.evaluate(*first)).length();
        let second_distance = (requested_point - graph_edge.curve.evaluate(*second)).length();
        first_distance.total_cmp(&second_distance)
    });
    for endpoint in endpoints {
        let endpoint_point = graph_edge.curve.evaluate(endpoint);
        let certified = accumulated_tolerance_budget(
            0.0,
            tolerance,
            requested_point,
            endpoint_point,
        )
        .is_some_and(|budget| (requested_point - endpoint_point).length() <= budget);
        if certified
            && let Some(parameter) = mapping.brep_parameter_from_graph(endpoint)
        {
            return Ok(parameter);
        }
    }
    Err(ExactIntersectionWeldError::InvalidMappingParameter {
        graph_edge: graph_edge.id,
        brep_edge,
        stage,
        parameter_bits: graph_parameter.to_bits(),
        mapping_range_bits: [
            mapping.graph_subrange.0.to_bits(),
            mapping.graph_subrange.1.to_bits(),
        ],
    })
}

fn push_representable_pair(output: &mut Vec<(f32, f32)>, pair: (f32, f32)) {
    if output.last().is_some_and(|previous| {
        previous.0.to_bits() == pair.0.to_bits() || previous.1.to_bits() == pair.1.to_bits()
    }) {
        return;
    }
    output.push(pair);
}

pub(super) fn apply_edge_replacements(
    topology: &mut BRepTopology,
    replacements: &[EdgeReplacement],
    tolerance: f32,
) -> Result<(), ExactIntersectionWeldError> {
    for loop_item in &mut topology.loops {
        for occurrence in &mut loop_item.edges {
            if let Some(replacement) = replacements
                .iter()
                .find(|item| item.source == occurrence.edge_id)
            {
                occurrence.edge_id = replacement.target;
                if replacement.reverses_orientation() {
                    occurrence.orientation = match occurrence.orientation {
                        EdgeOrientation::Forward => EdgeOrientation::Reversed,
                        EdgeOrientation::Reversed => EdgeOrientation::Forward,
                    };
                }
            }
        }
    }
    let mut replaced_pcurves = Vec::new();
    for (pcurve_index, pcurve) in topology.pcurves.iter_mut().enumerate() {
        if let Some(replacement) = replacements
            .iter()
            .find(|item| item.source == pcurve.edge_id)
        {
            let reparameterized = pcurve
                .curve
                .piecewise_reparameterized(&replacement.parameter_correspondence, tolerance);
            pcurve.curve = match reparameterized {
                Ok(curve) => curve,
                Err(error) => {
                    #[cfg(feature = "std")]
                    if crate::exact_boolean_trace::enabled() {
                        eprintln!(
                            "RCMG weld pcurve reparameterization failure: graph_edge={:?}, source_edge={:?}, target_edge={:?}, source_edge_range={:?}, target_edge_range={:?}, pcurve_range={:?}, correspondence={:?}, error={error:?}",
                            replacement.graph_edge,
                            replacement.source,
                            replacement.target,
                            topology.edges[replacement.source.0].parameter_range,
                            topology.edges[replacement.target.0].parameter_range,
                            pcurve.parameter_range,
                            replacement.parameter_correspondence,
                        );
                    }
                    return Err(ExactIntersectionWeldError::PCurveReparameterization {
                        graph_edge: replacement.graph_edge,
                        source_edge: replacement.source,
                        target_edge: replacement.target,
                        error: PCurveWeldFailure::Curve(error),
                        stage: PCurveWeldStage::CurveReparameterization,
                    });
                }
            };
            pcurve.edge_id = replacement.target;
            pcurve.parameter_range = topology.edges[replacement.target.0].parameter_range;
            replaced_pcurves.push((pcurve_index, replacement.clone()));
        }
    }
    for (pcurve_index, replacement) in replaced_pcurves {
        anchor_replaced_pcurve(topology, pcurve_index, &replacement, tolerance)?;
    }
    Ok(())
}

fn anchor_replaced_pcurve(
    topology: &mut BRepTopology,
    pcurve_index: usize,
    replacement: &EdgeReplacement,
    tolerance: f32,
) -> Result<(), ExactIntersectionWeldError> {
    let pcurve = topology
        .pcurves
        .get(pcurve_index)
        .cloned()
        .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
    let edge = topology
        .edges
        .get(replacement.target.0)
        .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
    let face = topology
        .faces
        .get(pcurve.face_id.0)
        .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
    let parameterization = FaceParameterization::from_geometry(&face.surface)
        .ok_or(migration_error(
            replacement,
            PCurveWeldStage::FaceParameterization,
            PCurveWeldFailure::SurfaceParameter(
                crate::ExactSurfaceParameterError::UnsupportedSurface,
            ),
        ))?;
    let start_vertex = topology
        .vertices
        .get(edge.start_vertex.0)
        .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
    let end_vertex = topology
        .vertices
        .get(edge.end_vertex.0)
        .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
    let start_projection_tolerance = vertex_projection_tolerance(
        start_vertex.point,
        start_vertex.tolerance,
        tolerance,
    )
    .map_err(|error| migration_error(replacement, PCurveWeldStage::StartProjection, error))?;
    let end_projection_tolerance =
        vertex_projection_tolerance(end_vertex.point, end_vertex.tolerance, tolerance)
            .map_err(|error| {
                migration_error(replacement, PCurveWeldStage::EndProjection, error)
            })?;
    let mut start_anchor = parameterization
        .project(start_vertex.point, start_projection_tolerance)
        .map_err(|error| {
            migration_error(
                replacement,
                PCurveWeldStage::StartProjection,
                PCurveWeldFailure::SurfaceParameter(error),
            )
        })?;
    let mut end_anchor = parameterization
        .project(end_vertex.point, end_projection_tolerance)
        .map_err(|error| {
            migration_error(
                replacement,
                PCurveWeldStage::EndProjection,
                PCurveWeldFailure::SurfaceParameter(error),
            )
        })?;
    let start = pcurve
        .curve
        .evaluate(edge.parameter_range.0)
        .map_err(|error| {
            migration_error(
                replacement,
                PCurveWeldStage::StartEvaluation,
                PCurveWeldFailure::Curve(error),
            )
        })?;
    let end = pcurve
        .curve
        .evaluate(edge.parameter_range.1)
        .map_err(|error| {
            migration_error(
                replacement,
                PCurveWeldStage::EndEvaluation,
                PCurveWeldFailure::Curve(error),
            )
        })?;
    align_periodic_parameter(&mut start_anchor, start, parameterization.u_period());
    align_periodic_parameter(&mut end_anchor, end, parameterization.u_period());
    certify_anchor(
        parameterization,
        start_anchor,
        start_vertex.point,
        start_vertex.tolerance,
        tolerance,
    )
    .map_err(|error| {
        migration_error(replacement, PCurveWeldStage::StartCertification, error)
    })?;
    certify_anchor(
        parameterization,
        end_anchor,
        end_vertex.point,
        end_vertex.tolerance,
        tolerance,
    )
    .map_err(|error| migration_error(replacement, PCurveWeldStage::EndCertification, error))?;
    let repair_tolerance = uv_distance(start, start_anchor)
        .max(uv_distance(end, end_anchor))
        .max(tolerance);
    topology.pcurves[pcurve_index].curve = anchor_parameter_endpoints(
        pcurve.curve,
        edge.parameter_range,
        start_anchor,
        end_anchor,
        repair_tolerance,
    )
    .map_err(|error| {
        migration_error(
            replacement,
            PCurveWeldStage::EndpointAnchoring,
            PCurveWeldFailure::EndpointAnchor(error),
        )
    })?;
    Ok(())
}

fn certify_anchor(
    parameterization: FaceParameterization<'_>,
    uv: [f32; 2],
    vertex: XYZ<f32>,
    vertex_tolerance: f32,
    operation_tolerance: f32,
) -> Result<(), PCurveWeldFailure> {
    let point = parameterization.evaluate(uv);
    let budget = accumulated_tolerance_budget(
        vertex_tolerance,
        operation_tolerance,
        point,
        vertex,
    )
    .ok_or(PCurveWeldFailure::SurfaceParameter(
        crate::ExactSurfaceParameterError::NonFiniteGeometry,
    ))?;
    let residual = (point - vertex).length();
    (residual <= budget)
        .then_some(())
        .ok_or(PCurveWeldFailure::SurfaceCertificate {
            residual_bits: residual.to_bits(),
            tolerance_bits: budget.to_bits(),
        })
}

fn vertex_projection_tolerance(
    point: XYZ<f32>,
    vertex_tolerance: f32,
    operation_tolerance: f32,
) -> Result<f32, PCurveWeldFailure> {
    accumulated_tolerance_budget(
        vertex_tolerance,
        operation_tolerance,
        point,
        point,
    )
    .ok_or(PCurveWeldFailure::SurfaceParameter(
        crate::ExactSurfaceParameterError::NonFiniteGeometry,
    ))
}

fn align_periodic_parameter(anchor: &mut [f32; 2], reference: [f32; 2], period: f32) {
    if period.is_finite() && period > 0.0 {
        anchor[0] += ((reference[0] - anchor[0]) / period).round() * period;
    }
}

fn uv_distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    (first[0] - second[0]).hypot(first[1] - second[1])
}

fn migration_error(
    replacement: &EdgeReplacement,
    stage: PCurveWeldStage,
    error: PCurveWeldFailure,
) -> ExactIntersectionWeldError {
    ExactIntersectionWeldError::PCurveReparameterization {
        graph_edge: replacement.graph_edge,
        source_edge: replacement.source,
        target_edge: replacement.target,
        error,
        stage,
    }
}
