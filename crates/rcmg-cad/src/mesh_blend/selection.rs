//! 从三角网格建立稳定边目录、语义面和连续边链。

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};
use rcmg_core::{DisjointSet, XYZ};

use super::math::{cross, dot, unit};
use super::types::{MeshBlendEdge, MeshBlendError, MeshBlendSelection, MeshBlendSemanticFace};

type MeshEdgeChain = (Vec<[usize; 2]>, bool);

/// 解析参数化特征使用的稳定边选择。
///
/// 边索引对应 `edge_catalog` 中按无向顶点对字典序排列的条目。相邻且共面的三角形会
/// 先合并为语义面，随后把具有相同双侧语义面的连续选中边组合为逻辑边链。
pub fn resolve_mesh_blend_selection(
    vertices: &[XYZ<f32>],
    faces: &[[usize; 3]],
    selected_edge_indices: &[usize],
    tolerance: f32,
) -> Result<MeshBlendSelection, MeshBlendError> {
    if vertices.is_empty()
        || faces.is_empty()
        || selected_edge_indices.is_empty()
        || !tolerance.is_finite()
        || tolerance <= 0.0
    {
        return Err(MeshBlendError::InvalidParameter);
    }
    if faces.iter().flatten().any(|index| *index >= vertices.len()) {
        return Err(MeshBlendError::InvalidReference);
    }

    let normals = faces
        .iter()
        .map(|face| {
            unit(
                cross(
                    vertices[face[1]] - vertices[face[0]],
                    vertices[face[2]] - vertices[face[0]],
                ),
                tolerance,
            )
            .ok_or(MeshBlendError::OffsetDegenerate)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let edge_faces = edge_incidence(faces)?;
    let mut disjoint = DisjointSet::with_len(faces.len());
    for incident in edge_faces.values().filter(|incident| incident.len() == 2) {
        if coplanar(
            faces[incident[0]],
            faces[incident[1]],
            normals[incident[0]],
            normals[incident[1]],
            vertices,
            tolerance,
        ) {
            disjoint
                .union(incident[0], incident[1])
                .map_err(|_| MeshBlendError::InvalidReference)?;
        }
    }

    let (semantic_faces, triangle_groups) = semantic_faces(&mut disjoint, faces.len())?;
    let edge_catalog = edge_faces
        .keys()
        .map(|&(first, second)| [first, second])
        .collect::<Vec<_>>();
    let selected = selected_edge_indices
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    if selected.len() != selected_edge_indices.len()
        || selected.iter().any(|index| *index >= edge_catalog.len())
    {
        return Err(MeshBlendError::InvalidReference);
    }

    let mut by_face_pair = BTreeMap::<[usize; 2], Vec<[usize; 2]>>::new();
    for edge_index in selected {
        let segment = edge_catalog[edge_index];
        let incident = &edge_faces[&(segment[0], segment[1])];
        if incident.len() != 2 {
            return Err(MeshBlendError::NonManifoldSelection);
        }
        let mut pair = [triangle_groups[incident[0]], triangle_groups[incident[1]]];
        if pair[0] == pair[1] {
            return Err(MeshBlendError::NonManifoldSelection);
        }
        pair.sort_unstable();
        by_face_pair.entry(pair).or_default().push(segment);
    }

    let mut selected_edges = Vec::new();
    for (adjacent_faces, segments) in by_face_pair {
        for (segments, closed) in edge_chains(&segments)? {
            selected_edges.push(MeshBlendEdge {
                segments,
                adjacent_faces,
                closed,
            });
        }
    }
    Ok(MeshBlendSelection {
        edge_catalog,
        semantic_faces,
        selected_edges,
    })
}

fn edge_incidence(
    faces: &[[usize; 3]],
) -> Result<BTreeMap<(usize, usize), Vec<usize>>, MeshBlendError> {
    let mut edges = BTreeMap::<(usize, usize), Vec<usize>>::new();
    for (face_index, face) in faces.iter().enumerate() {
        for edge in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
            let key = if edge.0 < edge.1 {
                edge
            } else {
                (edge.1, edge.0)
            };
            let incident = edges.entry(key).or_default();
            incident.push(face_index);
            if incident.len() > 2 {
                return Err(MeshBlendError::NonManifoldSelection);
            }
        }
    }
    Ok(edges)
}

fn coplanar(
    first: [usize; 3],
    second: [usize; 3],
    first_normal: XYZ<f32>,
    second_normal: XYZ<f32>,
    vertices: &[XYZ<f32>],
    tolerance: f32,
) -> bool {
    let angular_tolerance = tolerance.min(1.0e-3);
    dot(first_normal, second_normal).abs() >= 1.0 - angular_tolerance
        && dot(vertices[second[0]] - vertices[first[0]], first_normal).abs() <= tolerance
}

fn semantic_faces(
    disjoint: &mut DisjointSet,
    triangle_count: usize,
) -> Result<(Vec<MeshBlendSemanticFace>, Vec<usize>), MeshBlendError> {
    let mut roots = BTreeMap::<usize, usize>::new();
    let mut groups = Vec::<MeshBlendSemanticFace>::new();
    let mut triangle_groups = vec![0; triangle_count];
    for (triangle, triangle_group) in triangle_groups.iter_mut().enumerate() {
        // 并查集与三角形数量同步创建，索引错误代表输入引用失效。
        let root = disjoint
            .find(triangle)
            .map_err(|_| MeshBlendError::InvalidReference)?;
        let group = *roots.entry(root).or_insert_with(|| {
            groups.push(MeshBlendSemanticFace {
                triangles: Vec::new(),
            });
            groups.len() - 1
        });
        groups[group].triangles.push(triangle);
        *triangle_group = group;
    }
    Ok((groups, triangle_groups))
}

fn edge_chains(segments: &[[usize; 2]]) -> Result<Vec<MeshEdgeChain>, MeshBlendError> {
    let mut adjacency = BTreeMap::<usize, Vec<usize>>::new();
    for (index, segment) in segments.iter().enumerate() {
        adjacency.entry(segment[0]).or_default().push(index);
        adjacency.entry(segment[1]).or_default().push(index);
    }
    if adjacency.values().any(|incident| incident.len() > 2) {
        return Err(MeshBlendError::NonManifoldSelection);
    }
    let mut visited = vec![false; segments.len()];
    let mut chains = Vec::new();
    let starts = adjacency
        .iter()
        .filter(|(_, incident)| incident.len() == 1)
        .map(|(&vertex, incident)| (vertex, incident[0]))
        .collect::<Vec<_>>();
    for (start, edge) in starts {
        if !visited[edge] {
            chains.push(walk_chain(start, edge, segments, &adjacency, &mut visited));
        }
    }
    for edge in 0..segments.len() {
        if !visited[edge] {
            chains.push(walk_chain(
                segments[edge][0],
                edge,
                segments,
                &adjacency,
                &mut visited,
            ));
        }
    }
    Ok(chains)
}

fn walk_chain(
    start: usize,
    first_edge: usize,
    segments: &[[usize; 2]],
    adjacency: &BTreeMap<usize, Vec<usize>>,
    visited: &mut [bool],
) -> (Vec<[usize; 2]>, bool) {
    let mut chain = Vec::new();
    let mut vertex = start;
    let mut edge = first_edge;
    loop {
        visited[edge] = true;
        let segment = segments[edge];
        let next = if segment[0] == vertex {
            segment[1]
        } else {
            segment[0]
        };
        chain.push([vertex, next]);
        let next_edge = adjacency[&next]
            .iter()
            .copied()
            .find(|candidate| !visited[*candidate]);
        let Some(candidate) = next_edge else {
            return (chain, next == start);
        };
        vertex = next;
        edge = candidate;
    }
}
