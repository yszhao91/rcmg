use alloc::collections::{BTreeMap, BTreeSet};

use super::types::push;
use super::{
    ExactBRepValidationIssueKind as Kind, ExactBRepValidationOptions as Options,
    ExactBRepValidationReport as Report, ExactTopologyEntity as Entity,
    ExactValidationSeverity as Severity,
};
use crate::{BRepTopology, EdgeOrientation, FaceId, LoopId};

pub(super) fn validate_model(topology: &BRepTopology, options: Options, report: &mut Report) {
    validate_vertices(topology, report);
    validate_edges(topology, report);
    validate_loops(topology, report);
    let owners = validate_faces(topology, options, report);
    validate_pcurves(topology, options, report);
    validate_orphans(topology, options, &owners, report);
}

fn validate_vertices(topology: &BRepTopology, report: &mut Report) {
    for (slot, vertex) in topology.vertices.iter().enumerate() {
        if vertex.id.0 != slot {
            push(
                report,
                Severity::Error,
                Entity::Vertex(vertex.id),
                Kind::IdSlotMismatch {
                    expected: slot,
                    actual: vertex.id.0,
                },
            );
        }
        if !vertex.point.x.is_finite() || !vertex.point.y.is_finite() || !vertex.point.z.is_finite()
        {
            push(
                report,
                Severity::Error,
                Entity::Vertex(vertex.id),
                Kind::NonFiniteVertex,
            );
        }
        if !vertex.tolerance.is_finite() || vertex.tolerance < 0.0 {
            push(
                report,
                Severity::Error,
                Entity::Vertex(vertex.id),
                Kind::InvalidVertexTolerance,
            );
        }
    }
}

fn validate_edges(topology: &BRepTopology, report: &mut Report) {
    for (slot, edge) in topology.edges.iter().enumerate() {
        if edge.id.0 != slot {
            push(
                report,
                Severity::Error,
                Entity::Edge(edge.id),
                Kind::IdSlotMismatch {
                    expected: slot,
                    actual: edge.id.0,
                },
            );
        }
        for vertex in [edge.start_vertex, edge.end_vertex] {
            if topology.get_vertex(vertex).is_none() {
                push(
                    report,
                    Severity::Error,
                    Entity::Edge(edge.id),
                    Kind::MissingEdgeVertex(vertex),
                );
            }
        }
        let (start, end) = edge.parameter_range;
        if !start.is_finite() || !end.is_finite() || end <= start {
            push(
                report,
                Severity::Error,
                Entity::Edge(edge.id),
                Kind::InvalidEdgeParameterRange,
            );
        }
    }
}

fn validate_loops(topology: &BRepTopology, report: &mut Report) {
    for (slot, loop_item) in topology.loops.iter().enumerate() {
        if loop_item.id.0 != slot {
            push(
                report,
                Severity::Error,
                Entity::Loop(loop_item.id),
                Kind::IdSlotMismatch {
                    expected: slot,
                    actual: loop_item.id.0,
                },
            );
        }
        if loop_item.edges.is_empty() {
            push(
                report,
                Severity::Error,
                Entity::Loop(loop_item.id),
                Kind::EmptyLoop,
            );
            continue;
        }
        let mut endpoints = alloc::vec::Vec::new();
        for occurrence in &loop_item.edges {
            let Some(edge) = topology.get_edge(occurrence.edge_id) else {
                push(
                    report,
                    Severity::Error,
                    Entity::Loop(loop_item.id),
                    Kind::MissingLoopEdge(occurrence.edge_id),
                );
                continue;
            };
            endpoints.push(match occurrence.orientation {
                EdgeOrientation::Forward => (edge.start_vertex, edge.end_vertex),
                EdgeOrientation::Reversed => (edge.end_vertex, edge.start_vertex),
            });
        }
        for index in 1..endpoints.len() {
            if endpoints[index - 1].1 != endpoints[index].0 {
                push(
                    report,
                    Severity::Error,
                    Entity::Loop(loop_item.id),
                    Kind::DisconnectedLoop {
                        edge_index: index,
                        expected: endpoints[index - 1].1,
                        actual: endpoints[index].0,
                    },
                );
            }
        }
        if let (Some(first), Some(last)) = (endpoints.first(), endpoints.last())
            && last.1 != first.0
        {
            push(
                report,
                Severity::Error,
                Entity::Loop(loop_item.id),
                Kind::OpenLoop {
                    start: first.0,
                    end: last.1,
                },
            );
        }
    }
}

fn validate_faces(
    topology: &BRepTopology,
    options: Options,
    report: &mut Report,
) -> BTreeMap<usize, FaceId> {
    let mut owners = BTreeMap::new();
    for (slot, face) in topology.faces.iter().enumerate() {
        if face.id.0 != slot {
            push(
                report,
                Severity::Error,
                Entity::Face(face.id),
                Kind::IdSlotMismatch {
                    expected: slot,
                    actual: face.id.0,
                },
            );
        }
        let mut loops = BTreeSet::new();
        validate_face_loop(
            topology,
            face.id,
            face.outer_loop,
            true,
            &mut loops,
            &mut owners,
            report,
        );
        for loop_id in &face.inner_loops {
            validate_face_loop(
                topology,
                face.id,
                *loop_id,
                false,
                &mut loops,
                &mut owners,
                report,
            );
        }
        if options.require_pcurves {
            for loop_id in loops {
                if let Some(loop_item) = topology.get_loop(LoopId(loop_id)) {
                    for edge_index in 0..loop_item.edges.len() {
                        if topology.pcurve(face.id, loop_item.id, edge_index).is_none() {
                            push(
                                report,
                                Severity::Error,
                                Entity::Face(face.id),
                                Kind::MissingPCurve {
                                    loop_id: loop_item.id,
                                    edge_index,
                                },
                            );
                        }
                    }
                }
            }
        }
    }
    owners
}

fn validate_face_loop(
    topology: &BRepTopology,
    face_id: FaceId,
    loop_id: LoopId,
    expected_outer: bool,
    loops: &mut BTreeSet<usize>,
    owners: &mut BTreeMap<usize, FaceId>,
    report: &mut Report,
) {
    if !loops.insert(loop_id.0) {
        push(
            report,
            Severity::Error,
            Entity::Face(face_id),
            Kind::DuplicateFaceLoop(loop_id),
        );
    }
    let Some(loop_item) = topology.get_loop(loop_id) else {
        push(
            report,
            Severity::Error,
            Entity::Face(face_id),
            Kind::MissingFaceLoop(loop_id),
        );
        return;
    };
    if loop_item.is_outer != expected_outer {
        push(
            report,
            Severity::Error,
            Entity::Loop(loop_id),
            Kind::LoopRoleMismatch,
        );
    }
    if let Some(first) = owners.insert(loop_id.0, face_id)
        && first != face_id
    {
        push(
            report,
            Severity::Error,
            Entity::Loop(loop_id),
            Kind::LoopOwnedByMultipleFaces {
                first,
                second: face_id,
            },
        );
    }
}

fn validate_pcurves(topology: &BRepTopology, options: Options, report: &mut Report) {
    let mut keys = BTreeSet::new();
    for (index, pcurve) in topology.pcurves.iter().enumerate() {
        let key = (pcurve.face_id.0, pcurve.loop_id.0, pcurve.edge_index);
        if !keys.insert(key) {
            push(
                report,
                Severity::Error,
                Entity::PCurve(index),
                Kind::DuplicatePCurve,
            );
        }
        let occurrence = topology
            .get_face(pcurve.face_id)
            .filter(|face| {
                face.outer_loop == pcurve.loop_id || face.inner_loops.contains(&pcurve.loop_id)
            })
            .and_then(|_| topology.get_loop(pcurve.loop_id))
            .and_then(|loop_item| loop_item.edges.get(pcurve.edge_index));
        if occurrence.is_none_or(|item| item.edge_id != pcurve.edge_id) {
            push(
                report,
                Severity::Error,
                Entity::PCurve(index),
                Kind::InvalidPCurveReference,
            );
            continue;
        }
        let Some(edge) = topology.get_edge(pcurve.edge_id) else {
            continue;
        };
        let delta = (pcurve.parameter_range.0 - edge.parameter_range.0)
            .abs()
            .max((pcurve.parameter_range.1 - edge.parameter_range.1).abs());
        if !pcurve.parameter_range.0.is_finite()
            || !pcurve.parameter_range.1.is_finite()
            || pcurve.parameter_range.1 <= pcurve.parameter_range.0
            || delta > options.parameter_tolerance
        {
            push(
                report,
                Severity::Error,
                Entity::PCurve(index),
                Kind::InvalidPCurveParameterRange,
            );
        }
    }
}

fn validate_orphans(
    topology: &BRepTopology,
    options: Options,
    loop_owners: &BTreeMap<usize, FaceId>,
    report: &mut Report,
) {
    let severity = if options.reject_orphans {
        Severity::Error
    } else {
        Severity::Warning
    };
    let used_edges: BTreeSet<_> = topology
        .loops
        .iter()
        .flat_map(|item| item.edges.iter().map(|edge| edge.edge_id.0))
        .collect();
    let used_vertices: BTreeSet<_> = topology
        .edges
        .iter()
        .flat_map(|edge| [edge.start_vertex.0, edge.end_vertex.0])
        .collect();
    for vertex in &topology.vertices {
        if !used_vertices.contains(&vertex.id.0) {
            push(report, severity, Entity::Vertex(vertex.id), Kind::Orphan);
        }
    }
    for edge in &topology.edges {
        if !used_edges.contains(&edge.id.0) {
            push(report, severity, Entity::Edge(edge.id), Kind::Orphan);
        }
    }
    for loop_item in &topology.loops {
        if !loop_owners.contains_key(&loop_item.id.0) {
            push(report, severity, Entity::Loop(loop_item.id), Kind::Orphan);
        }
    }
}
