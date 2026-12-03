//! 边界切分后复用记录到唯一子边的拓扑恢复。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, EdgeId};

use super::super::FaceFragmentLineageError;
use crate::exact_numeric_tolerance::accumulated_tolerance_budget;

#[derive(Debug, Clone, Copy)]
struct EndpointCertificate {
    point: XYZ<f32>,
    vertex_tolerance: f32,
}

/// 切分后子边与待迁移映射区间的关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SplitChildResolution {
    /// 子边参数域与映射参数域一致，可以吸附到子边完整参数域。
    Exact(EdgeId),
    /// 子边只包含映射参数域，迁移所有者时必须保留原映射子区间。
    Containing(EdgeId),
    /// 参数表示不一致，但三维端点证书证明两者等价。
    Spatial(EdgeId),
}

impl SplitChildResolution {
    pub(super) fn edge_id(self) -> EdgeId {
        match self {
            Self::Exact(edge_id) | Self::Containing(edge_id) | Self::Spatial(edge_id) => edge_id,
        }
    }

    pub(super) fn remapped_range(
        self,
        requested_range: (f32, f32),
        child_range: (f32, f32),
    ) -> (f32, f32) {
        match self {
            Self::Containing(_) => requested_range,
            Self::Exact(_) | Self::Spatial(_) => child_range,
        }
    }
}

pub(super) fn resolve(
    topology: &BRepTopology,
    brep_edge: EdgeId,
    requested_range: (f32, f32),
    candidates: &[EdgeId],
    operation_tolerance: f32,
) -> Result<SplitChildResolution, FaceFragmentLineageError> {
    if let Some(edge_id) = candidates.iter().copied().find(|edge_id| {
        super::parameter_range::matches(
            topology.edges[edge_id.0].parameter_range,
            requested_range,
        )
    }) {
        return Ok(SplitChildResolution::Exact(edge_id));
    }
    let mut containing = Vec::new();
    for edge_id in candidates.iter().copied() {
        let candidate_range = topology
            .get_edge(edge_id)
            .ok_or(FaceFragmentLineageError::InvalidInput)?
            .parameter_range;
        if contains_range(candidate_range, requested_range)
            || contains_range_with_endpoint_certificate(
                topology,
                edge_id,
                requested_range,
                operation_tolerance,
            )?
        {
            containing.push(edge_id);
        }
    }
    if let [edge_id] = containing.as_slice() {
        return Ok(SplitChildResolution::Containing(*edge_id));
    }
    let source = topology
        .get_edge(brep_edge)
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
    let requested = [
        rcmg_topo::evaluate_curve(&source.curve, requested_range.0),
        rcmg_topo::evaluate_curve(&source.curve, requested_range.1),
    ];
    let mut spatial = Vec::new();
    for edge_id in candidates.iter().copied() {
        let edge = topology
            .get_edge(edge_id)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let start_vertex = topology
            .get_vertex(edge.start_vertex)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let end_vertex = topology
            .get_vertex(edge.end_vertex)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let candidate = [
            EndpointCertificate {
                point: rcmg_topo::evaluate_curve(&edge.curve, edge.parameter_range.0),
                vertex_tolerance: start_vertex.tolerance,
            },
            EndpointCertificate {
                point: rcmg_topo::evaluate_curve(&edge.curve, edge.parameter_range.1),
                vertex_tolerance: end_vertex.tolerance,
            },
        ];
        if endpoints_match(requested, candidate, operation_tolerance)
            || endpoints_match(
                requested,
                [candidate[1], candidate[0]],
                operation_tolerance,
            )
        {
            spatial.push(edge_id);
        }
    }
    match spatial.as_slice() {
        [edge_id] => Ok(SplitChildResolution::Spatial(*edge_id)),
        _ => {
            trace_failed_candidates(
                topology,
                requested,
                requested_range,
                candidates,
                operation_tolerance,
            );
            Err(FaceFragmentLineageError::BoundaryReuseChildRemap {
                brep_edge,
                requested_range_bits: [requested_range.0.to_bits(), requested_range.1.to_bits()],
                candidate_range_bits: candidates
                    .iter()
                    .map(|edge_id| {
                        let range = topology.edges[edge_id.0].parameter_range;
                        [range.0.to_bits(), range.1.to_bits()]
                    })
                    .collect(),
            })
        }
    }
}

fn contains_range(container: (f32, f32), requested: (f32, f32)) -> bool {
    let container = (
        container.0.min(container.1),
        container.0.max(container.1),
    );
    let requested = (
        requested.0.min(requested.1),
        requested.0.max(requested.1),
    );
    requested.0 >= container.0 && requested.1 <= container.1
}

/// 只接纳浮点参数舍入造成的轻微越界，并以三维端点残差作为第二重证书。
fn contains_range_with_endpoint_certificate(
    topology: &BRepTopology,
    edge_id: EdgeId,
    requested_range: (f32, f32),
    operation_tolerance: f32,
) -> Result<bool, FaceFragmentLineageError> {
    let edge = topology
        .get_edge(edge_id)
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
    let (low, low_vertex, high, high_vertex) = if edge.parameter_range.0 <= edge.parameter_range.1
    {
        (
            edge.parameter_range.0,
            edge.start_vertex,
            edge.parameter_range.1,
            edge.end_vertex,
        )
    } else {
        (
            edge.parameter_range.1,
            edge.end_vertex,
            edge.parameter_range.0,
            edge.start_vertex,
        )
    };
    for parameter in [requested_range.0, requested_range.1] {
        let boundary = if parameter < low {
            Some((low, low_vertex))
        } else if parameter > high {
            Some((high, high_vertex))
        } else {
            None
        };
        let Some((boundary_parameter, vertex_id)) = boundary else {
            continue;
        };
        if !parameter_roundoff_equivalent(parameter, boundary_parameter) {
            return Ok(false);
        }
        let vertex = topology
            .get_vertex(vertex_id)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let requested = rcmg_topo::evaluate_curve(&edge.curve, parameter);
        let candidate = rcmg_topo::evaluate_curve(&edge.curve, boundary_parameter);
        let Some(budget) = accumulated_tolerance_budget(
            vertex.tolerance,
            operation_tolerance,
            requested,
            candidate,
        ) else {
            return Ok(false);
        };
        if (requested - candidate).length() > budget {
            return Ok(false);
        }
    }
    Ok(true)
}

fn parameter_roundoff_equivalent(first: f32, second: f32) -> bool {
    if !first.is_finite() || !second.is_finite() {
        return false;
    }
    let scale = first.abs().max(second.abs()).max(1.0);
    (first - second).abs() <= f32::EPSILON * scale * 8.0
}

#[cfg(feature = "std")]
fn trace_failed_candidates(
    topology: &BRepTopology,
    requested: [XYZ<f32>; 2],
    requested_range: (f32, f32),
    candidates: &[EdgeId],
    operation_tolerance: f32,
) {
    if !crate::exact_boolean_trace::enabled() {
        return;
    }
    for edge_id in candidates {
        let Some(edge) = topology.get_edge(*edge_id) else {
            continue;
        };
        let Some(start) = topology.get_vertex(edge.start_vertex) else {
            continue;
        };
        let Some(end) = topology.get_vertex(edge.end_vertex) else {
            continue;
        };
        let first = rcmg_topo::evaluate_curve(&edge.curve, edge.parameter_range.0);
        let second = rcmg_topo::evaluate_curve(&edge.curve, edge.parameter_range.1);
        eprintln!(
            "RCMG split-child certificate failure: candidate={edge_id:?}, requested_range={requested_range:?}, candidate_range={:?}, direct_distances=({:.9e},{:.9e}), reverse_distances=({:.9e},{:.9e}), vertex_tolerances=({:.9e},{:.9e}), operation_tolerance={operation_tolerance:.9e}",
            edge.parameter_range,
            (requested[0] - first).length(),
            (requested[1] - second).length(),
            (requested[0] - second).length(),
            (requested[1] - first).length(),
            start.tolerance,
            end.tolerance,
        );
    }
}

#[cfg(not(feature = "std"))]
fn trace_failed_candidates(
    _topology: &BRepTopology,
    _requested: [XYZ<f32>; 2],
    _requested_range: (f32, f32),
    _candidates: &[EdgeId],
    _operation_tolerance: f32,
) {
}

fn endpoints_match(
    requested: [XYZ<f32>; 2],
    candidate: [EndpointCertificate; 2],
    operation_tolerance: f32,
) -> bool {
    requested.into_iter().zip(candidate).all(|(requested, candidate)| {
        accumulated_tolerance_budget(
            candidate.vertex_tolerance,
            operation_tolerance,
            requested,
            candidate.point,
        )
        .is_some_and(|budget| (requested - candidate.point).length() <= budget)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_certificate_recovers_a_split_absorbed_by_vertex_tolerance() {
        let requested = [XYZ::new(8.0e-6, 0.0, 0.0), XYZ::new(1.0e-5, 0.0, 0.0)];
        let candidate = [
            EndpointCertificate {
                point: XYZ::ZERO,
                vertex_tolerance: 1.0e-5,
            },
            EndpointCertificate {
                point: XYZ::new(1.0e-5, 0.0, 0.0),
                vertex_tolerance: 0.0,
            },
        ];

        assert!(endpoints_match(requested, candidate, 1.0e-6));
        let without_vertex_budget = [
            EndpointCertificate {
                vertex_tolerance: 0.0,
                ..candidate[0]
            },
            candidate[1],
        ];
        assert!(!endpoints_match(requested, without_vertex_budget, 1.0e-6));
    }

    #[test]
    fn nonzero_requested_interval_selects_its_unique_parameter_child() {
        let requested = (3.1049266, 3.1108067);
        let children = [
            (1.5707964, 3.1017094),
            (3.1017094, 3.1031194),
            (3.1031194, 3.1046581),
            (3.1046581, core::f32::consts::PI),
        ];

        let containing = children
            .into_iter()
            .filter(|child| contains_range(*child, requested))
            .collect::<Vec<_>>();
        assert_eq!(containing, vec![(3.1046581, core::f32::consts::PI)]);
        assert!(contains_range(
            (core::f32::consts::PI, 3.1046581),
            (requested.1, requested.0),
        ));
    }

    #[test]
    fn containing_child_migration_preserves_the_planned_mapping_subrange() {
        let requested = (3.1049266, 3.1108067);
        let child = (3.1046581, core::f32::consts::PI);

        assert_eq!(
            SplitChildResolution::Containing(EdgeId(14)).remapped_range(requested, child),
            requested,
        );
        assert_eq!(
            SplitChildResolution::Exact(EdgeId(14)).remapped_range(requested, child),
            child,
        );
    }

    #[test]
    fn parameter_roundoff_slack_accepts_only_the_adjacent_child_boundary() {
        assert!(parameter_roundoff_equivalent(2.9635708, 2.963571));
        assert!(!parameter_roundoff_equivalent(2.9637837, 2.963571));
    }
}
