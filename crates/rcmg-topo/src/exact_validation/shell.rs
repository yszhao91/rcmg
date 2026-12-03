use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use super::types::push;
use super::{
    ExactBRepValidationIssueKind as Kind, ExactBRepValidationOptions as Options,
    ExactBRepValidationReport as Report, ExactShellAnalysis, ExactTopologyEntity as Entity,
    ExactValidationSeverity as Severity,
};
use crate::{BRepTopology, EdgeOrientation, FaceOrientation, ShellId};

pub(super) fn validate_shells(topology: &BRepTopology, options: Options, report: &mut Report) {
    let mut face_owners = BTreeMap::new();
    for (slot, shell) in topology.shells.iter().enumerate() {
        if shell.id.0 != slot {
            push(
                report,
                Severity::Error,
                Entity::Shell(shell.id),
                Kind::IdSlotMismatch {
                    expected: slot,
                    actual: shell.id.0,
                },
            );
        }
        if shell.faces.is_empty() {
            push(
                report,
                Severity::Error,
                Entity::Shell(shell.id),
                Kind::EmptyShell,
            );
        }
        let mut unique_faces = BTreeSet::new();
        for face_id in &shell.faces {
            if !unique_faces.insert(face_id.0) {
                push(
                    report,
                    Severity::Error,
                    Entity::Shell(shell.id),
                    Kind::DuplicateShellFace(*face_id),
                );
            }
            if topology.get_face(*face_id).is_none() {
                push(
                    report,
                    Severity::Error,
                    Entity::Shell(shell.id),
                    Kind::MissingShellFace(*face_id),
                );
            }
            if let Some(first) = face_owners.insert(face_id.0, shell.id)
                && first != shell.id
            {
                push(
                    report,
                    Severity::Error,
                    Entity::Face(*face_id),
                    Kind::FaceOwnedByMultipleShells {
                        first,
                        second: shell.id,
                    },
                );
            }
        }
        let analysis = analyze_shell(topology, slot, shell.id, &unique_faces, options, report);
        report.shells.push(analysis);
    }
    let severity = if options.reject_orphans {
        Severity::Error
    } else {
        Severity::Warning
    };
    for face in &topology.faces {
        if !face_owners.contains_key(&face.id.0) {
            push(report, severity, Entity::Face(face.id), Kind::Orphan);
        }
    }
}

fn analyze_shell(
    topology: &BRepTopology,
    shell_slot: usize,
    shell_id: ShellId,
    faces: &BTreeSet<usize>,
    options: Options,
    report: &mut Report,
) -> ExactShellAnalysis {
    // 使用实际槽位读取损坏模型，声明 ID 只用于稳定诊断，验证器不得因坏 ID panic。
    let shell = &topology.shells[shell_slot];
    let mut incidence: BTreeMap<usize, Vec<(usize, bool)>> = BTreeMap::new();
    let mut vertices = BTreeSet::new();
    let mut adjacency: BTreeMap<usize, BTreeSet<usize>> =
        faces.iter().map(|face| (*face, BTreeSet::new())).collect();
    for face_index in faces {
        let Some(face) = topology.faces.get(*face_index) else {
            continue;
        };
        for loop_id in core::iter::once(&face.outer_loop).chain(face.inner_loops.iter()) {
            let Some(loop_item) = topology.get_loop(*loop_id) else {
                continue;
            };
            for occurrence in &loop_item.edges {
                let Some(edge) = topology.get_edge(occurrence.edge_id) else {
                    continue;
                };
                vertices.insert(edge.start_vertex.0);
                vertices.insert(edge.end_vertex.0);
                if edge.degenerate {
                    continue;
                }
                let forward = (occurrence.orientation == EdgeOrientation::Forward)
                    == (face.orientation == FaceOrientation::Forward);
                incidence
                    .entry(edge.id.0)
                    .or_default()
                    .push((*face_index, forward));
            }
        }
    }
    let mut manifold = true;
    let mut orientable = true;
    let mut boundary = 0;
    for (edge_index, uses) in &incidence {
        if uses.len() == 1 {
            boundary += 1;
            let severity = if shell.closed {
                Severity::Error
            } else {
                Severity::Warning
            };
            push(
                report,
                severity,
                Entity::Shell(shell_id),
                Kind::BoundaryEdge(crate::EdgeId(*edge_index)),
            );
        } else if uses.len() > 2 {
            manifold = false;
            let severity = if options.allow_nonmanifold {
                Severity::Warning
            } else {
                Severity::Error
            };
            push(
                report,
                severity,
                Entity::Shell(shell_id),
                Kind::NonManifoldEdge {
                    edge_id: crate::EdgeId(*edge_index),
                    uses: uses.len(),
                },
            );
        }
        if uses.len() == 2 {
            adjacency.entry(uses[0].0).or_default().insert(uses[1].0);
            adjacency.entry(uses[1].0).or_default().insert(uses[0].0);
            if uses[0].1 == uses[1].1 {
                orientable = false;
                push(
                    report,
                    Severity::Error,
                    Entity::Shell(shell_id),
                    Kind::InconsistentEdgeOrientation(crate::EdgeId(*edge_index)),
                );
            }
        }
    }
    manifold &= validate_vertex_fans(topology, shell_id, &incidence, options, report);
    let components = connected_components(&adjacency);
    if components > 1 {
        push(
            report,
            Severity::Error,
            Entity::Shell(shell_id),
            Kind::DisconnectedShell { components },
        );
    }
    let closed = !incidence.is_empty()
        && boundary == 0
        && manifold
        && incidence.values().all(|uses| uses.len() == 2);
    if shell.closed != closed {
        let severity = if shell.closed {
            Severity::Error
        } else {
            Severity::Warning
        };
        push(
            report,
            severity,
            Entity::Shell(shell_id),
            Kind::ShellClosedFlagMismatch {
                declared: shell.closed,
                actual: closed,
            },
        );
    }
    // 带内环的面不是单一二维胞元：每个内环都会减少一个面胞元贡献。
    // 例如圆环面应贡献 0，而不是 1；否则含孔或台阶的闭合实体会被误判。
    let euler = euler_characteristic(
        vertices.len(),
        incidence.len(),
        faces
            .iter()
            .filter_map(|index| topology.faces.get(*index))
            .map(|face| face.inner_loops.len()),
    );
    let genus = if closed && manifold && orientable && components == 1 {
        let numerator = 2 - euler;
        if numerator >= 0 && numerator % 2 == 0 {
            Some((numerator / 2) as usize)
        } else {
            push(
                report,
                Severity::Error,
                Entity::Shell(shell_id),
                Kind::InvalidEulerCharacteristic(euler),
            );
            None
        }
    } else {
        None
    };
    ExactShellAnalysis {
        shell_id,
        closed,
        manifold,
        orientable,
        connected_components: components,
        vertices: vertices.len(),
        edges: incidence.len(),
        faces: faces.len(),
        euler_characteristic: euler,
        genus,
    }
}

/// 计算壳体的 Euler 特征；带孔面按其二维胞元分解贡献计数。
pub(super) fn euler_characteristic(
    vertex_count: usize,
    edge_count: usize,
    face_inner_loop_counts: impl IntoIterator<Item = usize>,
) -> i64 {
    let face_cell_count = face_inner_loop_counts
        .into_iter()
        .map(|inner_loop_count| 1_i64 - inner_loop_count as i64)
        .sum::<i64>();
    vertex_count as i64 - edge_count as i64 + face_cell_count
}

fn validate_vertex_fans(
    topology: &BRepTopology,
    shell_id: ShellId,
    incidence: &BTreeMap<usize, Vec<(usize, bool)>>,
    options: Options,
    report: &mut Report,
) -> bool {
    let mut face_sets: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    let mut local_adjacency: BTreeMap<usize, BTreeMap<usize, BTreeSet<usize>>> = BTreeMap::new();
    let mut boundary_degree: BTreeMap<usize, usize> = BTreeMap::new();
    for (edge_index, uses) in incidence {
        let Some(edge) = topology.edges.get(*edge_index) else {
            continue;
        };
        for vertex in [edge.start_vertex.0, edge.end_vertex.0] {
            let faces = face_sets.entry(vertex).or_default();
            faces.extend(uses.iter().map(|item| item.0));
            if uses.len() == 1 {
                *boundary_degree.entry(vertex).or_default() += 1;
            } else if uses.len() == 2 {
                local_adjacency
                    .entry(vertex)
                    .or_default()
                    .entry(uses[0].0)
                    .or_default()
                    .insert(uses[1].0);
                local_adjacency
                    .entry(vertex)
                    .or_default()
                    .entry(uses[1].0)
                    .or_default()
                    .insert(uses[0].0);
            }
        }
    }
    let mut valid = true;
    for (vertex, faces) in face_sets {
        let adjacency = local_adjacency.entry(vertex).or_default();
        for face in &faces {
            adjacency.entry(*face).or_default();
        }
        let fans = connected_components(adjacency);
        let boundary_edges = boundary_degree.get(&vertex).copied().unwrap_or(0);
        if fans > 1 || boundary_edges > 2 {
            valid = false;
            let severity = if options.allow_nonmanifold {
                Severity::Warning
            } else {
                Severity::Error
            };
            push(
                report,
                severity,
                Entity::Shell(shell_id),
                Kind::NonManifoldVertex {
                    vertex_id: crate::VertexId(vertex),
                    fans,
                    boundary_edges,
                },
            );
        }
    }
    valid
}

fn connected_components(adjacency: &BTreeMap<usize, BTreeSet<usize>>) -> usize {
    let mut remaining: BTreeSet<_> = adjacency.keys().copied().collect();
    let mut components = 0;
    while let Some(seed) = remaining.pop_first() {
        components += 1;
        let mut pending = Vec::from([seed]);
        while let Some(face) = pending.pop() {
            if let Some(neighbors) = adjacency.get(&face) {
                for neighbor in neighbors {
                    if remaining.remove(neighbor) {
                        pending.push(*neighbor);
                    }
                }
            }
        }
    }
    components
}
