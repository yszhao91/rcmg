//! 缝合结果的面邻接、定向与壳装配。

#[cfg(test)]
mod tests;

use alloc::{collections::BTreeMap, string::ToString, vec, vec::Vec};
use rcmg_topo::{BRepTopology, EdgeId, EdgeOrientation, FaceId, FaceOrientation};

use super::{
    BRepNonManifoldEdgeUse, BRepOrientationConflictStep, BRepSewingElement,
    BRepSewingProvenance, BRepSewnShell, ExactBRepSewingError, ExactBRepSewingOptions,
};

pub(super) fn assemble_shells(
    topology: &mut BRepTopology,
    options: ExactBRepSewingOptions,
    provenance: &mut Vec<BRepSewingProvenance>,
) -> Result<Vec<BRepSewnShell>, ExactBRepSewingError> {
    let uses = edge_uses(topology)?;
    let mut adjacency = vec![Vec::<(usize, bool, EdgeId)>::new(); topology.faces.len()];
    for (edge, values) in &uses {
        if values.len() > 2 {
            let diagnostic_uses = values
                .iter()
                .map(|(face, forward)| BRepNonManifoldEdgeUse {
                    face: *face,
                    source_name: provenance
                        .iter()
                        .find_map(|item| match item.element {
                            BRepSewingElement::Face(face_id) if face_id.0 == *face => {
                                Some(item.source_name.clone())
                            }
                            _ => None,
                        })
                        .unwrap_or_else(|| "<unknown>".to_string()),
                    forward: *forward,
                })
                .collect();
            return Err(ExactBRepSewingError::NonManifoldEdge {
                edge: edge.0,
                uses: diagnostic_uses,
            });
        }
        if let [first, second] = values.as_slice() {
            let same = first.1 == second.1;
            adjacency[first.0].push((second.0, same, *edge));
            adjacency[second.0].push((first.0, same, *edge));
        }
    }
    let mut flips = vec![None; topology.faces.len()];
    let mut parents = vec![None; topology.faces.len()];
    let mut components = Vec::new();
    for root in 0..topology.faces.len() {
        if flips[root].is_some() {
            continue;
        }
        flips[root] = Some(false);
        let mut stack = vec![root];
        let mut component = Vec::new();
        while let Some(face) = stack.pop() {
            component.push(face);
            let current = flips[face].unwrap_or(false);
            for &(next, same, edge) in &adjacency[face] {
                let required = current ^ same;
                match flips[next] {
                    Some(value) if value != required => {
                        return Err(ExactBRepSewingError::NonOrientableShell {
                            edge: edge.0,
                            first_face: face,
                            second_face: next,
                            cycle: orientation_conflict_cycle(
                                topology, &uses, &parents, face, next, edge, same,
                            ),
                        });
                    }
                    Some(_) => {}
                    None => {
                        flips[next] = Some(required);
                        parents[next] = Some((face, edge, same));
                        stack.push(next);
                    }
                }
            }
        }
        components.push(component);
    }
    for (face, flip) in flips.into_iter().enumerate() {
        if flip.unwrap_or(false) {
            topology.faces[face].reverse_orientation();
        }
    }
    let mut result = Vec::new();
    for component in components {
        let boundary_edges = uses
            .iter()
            .filter(|(edge, values)| {
                !topology.edges[edge.0].degenerate
                    && values.len() == 1
                    && values.iter().any(|item| component.contains(&item.0))
            })
            .map(|(edge, _)| *edge)
            .collect::<Vec<_>>();
        let boundary = boundary_edges.len();
        let closed = boundary == 0;
        if options.require_closed && !closed {
            let diagnostics = boundary_edges
                .iter()
                .take(16)
                .filter_map(|edge_id| {
                    let edge = topology.edges.get(edge_id.0)?;
                    let face = uses.get(edge_id)?.first()?.0;
                    let start = topology.vertices.get(edge.start_vertex.0)?.point;
                    let end = topology.vertices.get(edge.end_vertex.0)?.point;
                    Some(super::BRepOpenBoundaryEdge {
                        edge: edge_id.0,
                        face,
                        start_bits: [start.x.to_bits(), start.y.to_bits(), start.z.to_bits()],
                        end_bits: [end.x.to_bits(), end.y.to_bits(), end.z.to_bits()],
                    })
                })
                .collect();
            return Err(ExactBRepSewingError::OpenShell {
                first_edge: boundary_edges[0].0,
                boundary_edge_count: boundary,
                boundary_edges: diagnostics,
            });
        }
        let shell = topology.add_shell(closed);
        topology.shells[shell.0].faces = component.iter().map(|index| FaceId(*index)).collect();
        let solid = if closed && options.create_solids {
            Some(topology.add_solid(shell))
        } else {
            None
        };
        let source_name = component
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join("|");
        provenance.push(BRepSewingProvenance {
            source_name: source_name.clone(),
            role: "sewn_shell".to_string(),
            element: BRepSewingElement::Shell(shell),
        });
        if let Some(solid) = solid {
            provenance.push(BRepSewingProvenance {
                source_name,
                role: "sewn_solid".to_string(),
                element: BRepSewingElement::Solid(solid),
            });
        }
        result.push(BRepSewnShell {
            shell,
            closed,
            solid,
            face_count: component.len(),
            boundary_edge_count: boundary,
        });
    }
    Ok(result)
}

fn orientation_conflict_cycle(
    topology: &BRepTopology,
    uses: &BTreeMap<EdgeId, Vec<(usize, bool)>>,
    parents: &[Option<(usize, EdgeId, bool)>],
    first: usize,
    second: usize,
    conflict_edge: EdgeId,
    conflict_requires_flip: bool,
) -> Vec<BRepOrientationConflictStep> {
    let mut first_ancestors = vec![first];
    let mut cursor = first;
    while let Some((parent, _, _)) = parents[cursor] {
        first_ancestors.push(parent);
        cursor = parent;
    }
    let mut second_ancestors = vec![second];
    cursor = second;
    while let Some((parent, _, _)) = parents[cursor] {
        second_ancestors.push(parent);
        cursor = parent;
    }
    let common = first_ancestors
        .iter()
        .copied()
        .find(|ancestor| second_ancestors.contains(ancestor))
        .unwrap_or(first);

    let mut cycle = Vec::new();
    cursor = first;
    while cursor != common {
        let Some((parent, edge, requires_flip)) = parents[cursor] else {
            break;
        };
        cycle.push(conflict_step(
            topology,
            uses,
            edge,
            cursor,
            parent,
            requires_flip,
        ));
        cursor = parent;
    }
    let mut second_path = Vec::new();
    cursor = second;
    while cursor != common {
        let Some((parent, edge, requires_flip)) = parents[cursor] else {
            break;
        };
        second_path.push(conflict_step(
            topology,
            uses,
            edge,
            parent,
            cursor,
            requires_flip,
        ));
        cursor = parent;
    }
    second_path.reverse();
    cycle.extend(second_path);
    cycle.push(conflict_step(
        topology,
        uses,
        conflict_edge,
        second,
        first,
        conflict_requires_flip,
    ));
    cycle
}

fn conflict_step(
    topology: &BRepTopology,
    uses: &BTreeMap<EdgeId, Vec<(usize, bool)>>,
    edge: EdgeId,
    first_face: usize,
    second_face: usize,
    requires_flip: bool,
) -> BRepOrientationConflictStep {
    let directions = uses.get(&edge);
    let direction = |face| {
        directions
            .and_then(|values| values.iter().find(|value| value.0 == face))
            .is_some_and(|value| value.1)
    };
    let edge_anchor = topology
        .edges
        .get(edge.0)
        .and_then(|value| topology.vertices.get(value.start_vertex.0))
        .map(|vertex| alloc::format!("{:?}", vertex.point))
        .unwrap_or_else(|| "<invalid>".to_string());
    BRepOrientationConflictStep {
        edge: edge.0,
        first_face,
        second_face,
        requires_flip,
        first_forward: direction(first_face),
        second_forward: direction(second_face),
        edge_anchor,
    }
}

fn edge_uses(
    topology: &BRepTopology,
) -> Result<BTreeMap<EdgeId, Vec<(usize, bool)>>, ExactBRepSewingError> {
    let mut uses = BTreeMap::<EdgeId, Vec<(usize, bool)>>::new();
    for (face_index, face) in topology.faces.iter().enumerate() {
        for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            let loop_item = topology
                .loops
                .get(loop_id.0)
                .ok_or(ExactBRepSewingError::InvalidReference)?;
            for occurrence in &loop_item.edges {
                let edge = topology
                    .edges
                    .get(occurrence.edge_id.0)
                    .ok_or(ExactBRepSewingError::InvalidReference)?;
                if edge.degenerate {
                    continue;
                }
                let forward = (occurrence.orientation == EdgeOrientation::Forward)
                    != (face.orientation == FaceOrientation::Reversed);
                uses.entry(occurrence.edge_id)
                    .or_default()
                    .push((face_index, forward));
            }
        }
    }
    Ok(uses)
}
