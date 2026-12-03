//! 抽壳输入拓扑验证和边界提取。

use alloc::{collections::{BTreeMap, BTreeSet}, vec::Vec};

use super::ShellError;

#[derive(Debug, Default)]
struct EdgeUse {
    retained: Option<(usize, usize)>,
    removed: Option<(usize, usize)>,
    count: usize,
}

pub(super) struct ShellTopology {
    pub(super) retained_faces: Vec<[usize; 3]>,
    pub(super) inner_faces: Vec<[usize; 3]>,
    pub(super) boundary_edges: Vec<(usize, usize)>,
}

impl ShellTopology {
    pub(super) fn analyze(
        vertex_count: usize,
        faces: &[[usize; 3]],
        faces_to_remove: &[usize],
    ) -> Result<Self, ShellError> {
        let removed = faces_to_remove.iter().copied().collect::<BTreeSet<_>>();
        let mut retained_faces = Vec::new();
        let mut inner_faces = Vec::new();
        let mut edges = BTreeMap::<(usize, usize), EdgeUse>::new();

        for (face_index, face) in faces.iter().copied().enumerate() {
            if face.iter().any(|index| *index >= vertex_count) {
                return Err(ShellError::InvalidVertexIndex);
            }
            let is_removed = removed.contains(&face_index);
            if !is_removed {
                retained_faces.push(face);
                inner_faces.push([face[0], face[2], face[1]]);
            }
            for oriented in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
                let key = if oriented.0 < oriented.1 { oriented } else { (oriented.1, oriented.0) };
                let usage = edges.entry(key).or_default();
                usage.count += 1;
                if usage.count > 2 {
                    return Err(ShellError::TopologyError);
                }
                if is_removed { usage.removed = Some(oriented); } else { usage.retained = Some(oriented); }
            }
        }

        let boundary_edges = edges
            .values()
            .filter_map(|usage| match (usage.retained, usage.removed, usage.count) {
                (Some(retained), Some(_), _) => Some(retained),
                (Some(retained), None, 1) => Some(retained),
                _ => None,
            })
            .collect();

        Ok(Self { retained_faces, inner_faces, boundary_edges })
    }
}

pub(super) fn side_faces(
    boundary_edges: &[(usize, usize)],
    vertex_count: usize,
) -> Vec<[usize; 3]> {
    let mut faces = Vec::with_capacity(boundary_edges.len() * 2);
    for &(first, second) in boundary_edges {
        faces.push([first, second, first + vertex_count]);
        faces.push([second, second + vertex_count, first + vertex_count]);
    }
    faces
}
