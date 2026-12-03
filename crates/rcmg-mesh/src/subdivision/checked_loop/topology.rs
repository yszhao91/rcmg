//! Loop 细分输入的索引、方向、边与顶点扇形校验。

use super::LoopSubdivisionError;
use crate::simplification::IndexedTriangleMesh;
use crate::subdivision::vertex_links::{add_link, validate_vertex_links};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};

#[derive(Debug, Clone, Copy)]
pub(super) struct EdgeUse {
    first_forward: bool,
    opposites: [Option<usize>; 2],
    face_count: u8,
}

#[derive(Debug, Clone)]
pub(super) struct LoopTopology {
    pub(super) edges: BTreeMap<(usize, usize), EdgeUse>,
    pub(super) neighbors: Vec<BTreeSet<usize>>,
    pub(super) boundary_neighbors: Vec<Vec<usize>>,
}

impl EdgeUse {
    pub(super) const fn first_opposite(self) -> Option<usize> {
        self.opposites[0]
    }

    pub(super) const fn second_opposite(self) -> Option<usize> {
        self.opposites[1]
    }

    pub(super) const fn is_boundary(self) -> bool {
        self.face_count == 1
    }
}

pub(super) fn validate_topology(
    mesh: &IndexedTriangleMesh,
) -> Result<LoopTopology, LoopSubdivisionError> {
    for (vertex, position) in mesh.vertices.iter().enumerate() {
        if position.iter().any(|component| !component.is_finite()) {
            return Err(LoopSubdivisionError::NonFiniteVertex { vertex });
        }
    }

    let mut edges: BTreeMap<(usize, usize), EdgeUse> = BTreeMap::new();
    let mut neighbors = vec![BTreeSet::new(); mesh.vertices.len()];
    let mut links = vec![BTreeMap::new(); mesh.vertices.len()];
    let mut triangles = BTreeSet::new();

    for (triangle_index, triangle) in mesh.triangles.iter().copied().enumerate() {
        for vertex in triangle {
            if vertex >= mesh.vertices.len() {
                return Err(LoopSubdivisionError::IndexOutOfBounds {
                    triangle: triangle_index,
                    vertex,
                });
            }
        }
        if triangle[0] == triangle[1] || triangle[1] == triangle[2] || triangle[2] == triangle[0] {
            return Err(LoopSubdivisionError::RepeatedTriangleVertex {
                triangle: triangle_index,
            });
        }
        if !has_nonzero_area(triangle.map(|index| mesh.vertices[index])) {
            return Err(LoopSubdivisionError::DegenerateTriangle {
                triangle: triangle_index,
            });
        }
        let mut canonical = triangle;
        canonical.sort_unstable();
        if !triangles.insert(canonical) {
            return Err(LoopSubdivisionError::DuplicateTriangle {
                triangle: triangle_index,
            });
        }

        let [a, b, c] = triangle;
        add_link(&mut links, a, b, c);
        add_link(&mut links, b, c, a);
        add_link(&mut links, c, a, b);
        neighbors[a].extend([b, c]);
        neighbors[b].extend([a, c]);
        neighbors[c].extend([a, b]);

        for (from, to, opposite) in [(a, b, c), (b, c, a), (c, a, b)] {
            let key = ordered_edge(from, to);
            let forward = from < to;
            match edges.get_mut(&key) {
                Some(edge) if edge.face_count == 1 => {
                    if edge.first_forward == forward {
                        return Err(LoopSubdivisionError::InconsistentWinding {
                            first: key.0,
                            second: key.1,
                        });
                    }
                    edge.opposites[1] = Some(opposite);
                    edge.face_count = 2;
                }
                Some(_) => {
                    return Err(LoopSubdivisionError::NonManifoldEdge {
                        first: key.0,
                        second: key.1,
                    });
                }
                None => {
                    edges.insert(
                        key,
                        EdgeUse {
                            first_forward: forward,
                            opposites: [Some(opposite), None],
                            face_count: 1,
                        },
                    );
                }
            }
        }
    }

    let mut boundary_neighbors = vec![Vec::new(); mesh.vertices.len()];
    for (&(first, second), edge) in &edges {
        if edge.is_boundary() {
            boundary_neighbors[first].push(second);
            boundary_neighbors[second].push(first);
        }
    }
    validate_vertex_links(&links, &boundary_neighbors)
        .map_err(|vertex| LoopSubdivisionError::NonManifoldVertex { vertex })?;

    Ok(LoopTopology {
        edges,
        neighbors,
        boundary_neighbors,
    })
}

fn ordered_edge(first: usize, second: usize) -> (usize, usize) {
    if first < second {
        (first, second)
    } else {
        (second, first)
    }
}

fn has_nonzero_area(triangle: [[f32; 3]; 3]) -> bool {
    let a = triangle[0].map(f64::from);
    let b = triangle[1].map(f64::from);
    let c = triangle[2].map(f64::from);
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let cross = [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ];
    cross.iter().any(|component| *component != 0.0)
}
