//! 球面角补片的闭环和外壳拓扑装配。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, EdgeId, EdgeOrientation, FaceId, FaceOrientation, OrientedEdge, VertexId,
};

use crate::ExactFeatureError;

use super::super::{kernel, kernel_display};

pub(super) fn add_face_to_common_shell(
    topology: &mut BRepTopology,
    support_faces: &[FaceId],
    face: FaceId,
) -> Result<(), ExactFeatureError> {
    let shells = topology
        .shells
        .iter_mut()
        .filter(|shell| support_faces.iter().all(|item| shell.faces.contains(item)))
        .collect::<Vec<_>>();
    if shells.len() != 1 {
        return Err(kernel(
            "FILLET_CORNER_SHELL",
            "角补片支撑面必须属于唯一共同外壳",
        ));
    }
    shells
        .into_iter()
        .next()
        .expect("长度已验证")
        .add_face(face);
    Ok(())
}

pub(super) fn oriented_sphere_loop(
    topology: &BRepTopology,
    edges: &[EdgeId],
    center: XYZ<f32>,
    tolerance: f32,
) -> Result<Vec<OrientedEdge>, ExactFeatureError> {
    let mut result = connected_loop(topology, edges)?;
    if result.len() != 3 {
        return Err(kernel("FILLET_CORNER_LOOP", "球面补片必须由三条圆弧闭合"));
    }
    if !orient_against_existing_faces(topology, &mut result, FaceOrientation::Forward)? {
        let points = triangle_points(topology, &result);
        let outward = (points[0] + points[1] + points[2]) / 3.0 - center;
        orient_triangle(topology, &mut result, outward, tolerance)?;
    }
    Ok(result)
}

pub(super) fn oriented_loop_against_existing_faces(
    topology: &BRepTopology,
    edges: &[EdgeId],
    face_orientation: FaceOrientation,
) -> Result<Vec<OrientedEdge>, ExactFeatureError> {
    let mut result = connected_loop(topology, edges)?;
    if !orient_against_existing_faces(topology, &mut result, face_orientation)? {
        return Err(kernel(
            "FILLET_CORNER_LOOP_INCIDENCE",
            "角补片边界没有可用于确定外壳绕序的相邻面",
        ));
    }
    Ok(result)
}

fn connected_loop(
    topology: &BRepTopology,
    edges: &[EdgeId],
) -> Result<Vec<OrientedEdge>, ExactFeatureError> {
    let first = *edges.first().ok_or(ExactFeatureError::InvalidInput)?;
    let mut result = vec![OrientedEdge::forward(first)];
    let mut used = vec![first];
    let start = topology.edges[first.0].start_vertex;
    let mut current = topology.edges[first.0].end_vertex;
    while used.len() < edges.len() {
        let edge = edges
            .iter()
            .copied()
            .find(|edge| {
                !used.contains(edge)
                    && (topology.edges[edge.0].start_vertex == current
                        || topology.edges[edge.0].end_vertex == current)
            })
            .ok_or_else(|| kernel("FILLET_CORNER_LOOP", "球面补片圆弧无法组成连续闭环"))?;
        let item = if topology.edges[edge.0].start_vertex == current {
            OrientedEdge::forward(edge)
        } else {
            OrientedEdge::reversed(edge)
        };
        current = oriented_end(topology, item);
        used.push(edge);
        result.push(item);
    }
    if current != start || result.len() != edges.len() {
        return Err(kernel("FILLET_CORNER_LOOP", "角补片边界无法组成唯一连续闭环"));
    }
    Ok(result)
}

fn orient_against_existing_faces(
    topology: &BRepTopology,
    result: &mut Vec<OrientedEdge>,
    face_orientation: FaceOrientation,
) -> Result<bool, ExactFeatureError> {
    let existing = result
        .iter()
        .filter_map(|candidate| {
            let occurrences = topology
                .faces
                .iter()
                .flat_map(|face| {
                    let mut loops = alloc::vec![face.outer_loop];
                    loops.extend_from_slice(&face.inner_loops);
                    loops.into_iter().map(move |loop_id| (face, loop_id))
                })
                .flat_map(|(face, loop_id)| {
                    topology.loops[loop_id.0]
                        .edges
                        .iter()
                        .map(move |item| (face.orientation, item))
                })
                .filter(|(_, item)| item.edge_id == candidate.edge_id)
                .map(|(orientation, item)| effective_orientation(item.orientation, orientation))
                .collect::<Vec<_>>();
            match occurrences.as_slice() {
                [] => None,
                [orientation] => Some(Ok((candidate.edge_id, *orientation))),
                _ => Some(Err(kernel(
                    "FILLET_CORNER_LOOP_INCIDENCE",
                    "角补片边界边在装配前已被多张面占用",
                ))),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    if existing.is_empty() {
        return Ok(false);
    }
    let compatible = |items: &[OrientedEdge]| {
        existing.iter().all(|(edge, orientation)| {
            items
                .iter()
                .find(|item| item.edge_id == *edge)
                .is_some_and(|item| {
                    effective_orientation(item.orientation, face_orientation) != *orientation
                })
        })
    };
    if compatible(result) {
        return Ok(true);
    }
    reverse_loop(result);
    if compatible(result) {
        Ok(true)
    } else {
        Err(kernel_display(
            "FILLET_CORNER_LOOP_ORIENTATION",
            format_args!(
                "角补片闭环无法同时与全部相邻面保持反向边绕序: candidate={result:?}, existing={existing:?}"
            ),
        ))
    }
}

fn effective_orientation(
    edge: EdgeOrientation,
    face: FaceOrientation,
) -> EdgeOrientation {
    match face {
        FaceOrientation::Forward => edge,
        FaceOrientation::Reversed => match edge {
            EdgeOrientation::Forward => EdgeOrientation::Reversed,
            EdgeOrientation::Reversed => EdgeOrientation::Forward,
        },
    }
}

fn reverse_loop(result: &mut Vec<OrientedEdge>) {
    result.reverse();
    for item in result {
        item.orientation = match item.orientation {
            EdgeOrientation::Forward => EdgeOrientation::Reversed,
            EdgeOrientation::Reversed => EdgeOrientation::Forward,
        };
    }
}

fn triangle_points(topology: &BRepTopology, result: &[OrientedEdge]) -> [XYZ<f32>; 3] {
    core::array::from_fn(|index| topology.vertices[oriented_start(topology, result[index]).0].point)
}

fn orient_triangle(
    topology: &BRepTopology,
    result: &mut Vec<OrientedEdge>,
    outward: XYZ<f32>,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    let points = result
        .iter()
        .map(|item| topology.vertices[oriented_start(topology, *item).0].point)
        .collect::<Vec<_>>();
    let normal = (points[1] - points[0]).cross(points[2] - points[0]);
    if normal.length() <= tolerance || outward.length() <= tolerance {
        return Err(kernel("FILLET_CORNER_LOOP", "球面补片边界几何退化"));
    }
    if normal.dot(outward) < 0.0 {
        reverse_loop(result);
    }
    Ok(())
}

fn oriented_start(topology: &BRepTopology, edge: OrientedEdge) -> VertexId {
    match edge.orientation {
        EdgeOrientation::Forward => topology.edges[edge.edge_id.0].start_vertex,
        EdgeOrientation::Reversed => topology.edges[edge.edge_id.0].end_vertex,
    }
}

fn oriented_end(topology: &BRepTopology, edge: OrientedEdge) -> VertexId {
    match edge.orientation {
        EdgeOrientation::Forward => topology.edges[edge.edge_id.0].end_vertex,
        EdgeOrientation::Reversed => topology.edges[edge.edge_id.0].start_vertex,
    }
}
