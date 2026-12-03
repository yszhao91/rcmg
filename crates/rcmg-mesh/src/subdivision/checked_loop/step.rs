//! Loop 细分一轮的权重计算和确定性拓扑重建。

use super::{LoopSubdivisionError, topology::LoopTopology};
use crate::simplification::IndexedTriangleMesh;
use alloc::{collections::BTreeMap, vec::Vec};

pub(super) fn subdivide_once(
    mesh: &IndexedTriangleMesh,
    topology: &LoopTopology,
) -> Result<IndexedTriangleMesh, LoopSubdivisionError> {
    let mut vertices = mesh.vertices.clone();
    for vertex in 0..mesh.vertices.len() {
        let neighbors = &topology.neighbors[vertex];
        let boundary = &topology.boundary_neighbors[vertex];
        let position = if boundary.len() == 2 {
            blend(&[
                (mesh.vertices[vertex], 0.75),
                (mesh.vertices[boundary[0]], 0.125),
                (mesh.vertices[boundary[1]], 0.125),
            ])
        } else if neighbors.len() >= 3 {
            let valence = neighbors.len() as f64;
            let cosine = (core::f64::consts::TAU / valence).cos();
            let beta = (5.0 / 8.0 - (3.0 / 8.0 + cosine / 4.0).powi(2)) / valence;
            let mut weighted = to_f64(mesh.vertices[vertex]);
            for component in &mut weighted {
                *component *= 1.0 - valence * beta;
            }
            for neighbor in neighbors {
                add_scaled(&mut weighted, mesh.vertices[*neighbor], beta);
            }
            to_f32(weighted, vertex)?
        } else {
            mesh.vertices[vertex]
        };
        vertices[vertex] = position;
    }

    let mut edge_indices = BTreeMap::new();
    for (&(first, second), edge) in &topology.edges {
        let edge_vertex = vertices.len();
        let endpoint_sum = add(to_f64(mesh.vertices[first]), to_f64(mesh.vertices[second]));
        let point = match (edge.first_opposite(), edge.second_opposite()) {
            (Some(opposite_a), Some(opposite_b)) => {
                let mut point = scale(endpoint_sum, 3.0 / 8.0);
                add_scaled(&mut point, mesh.vertices[opposite_a], 1.0 / 8.0);
                add_scaled(&mut point, mesh.vertices[opposite_b], 1.0 / 8.0);
                point
            }
            (Some(_), None) if edge.is_boundary() => scale(endpoint_sum, 0.5),
            _ => return Err(LoopSubdivisionError::SizeOverflow),
        };
        vertices.push(to_f32(point, edge_vertex)?);
        edge_indices.insert((first, second), edge_vertex);
    }

    let triangle_capacity = mesh
        .triangles
        .len()
        .checked_mul(4)
        .ok_or(LoopSubdivisionError::SizeOverflow)?;
    let mut triangles = Vec::with_capacity(triangle_capacity);
    for [a, b, c] in &mesh.triangles {
        let ab = edge_indices[&ordered_edge(*a, *b)];
        let bc = edge_indices[&ordered_edge(*b, *c)];
        let ca = edge_indices[&ordered_edge(*c, *a)];
        triangles.extend([[*a, ab, ca], [*b, bc, ab], [*c, ca, bc], [ab, bc, ca]]);
    }
    Ok(IndexedTriangleMesh {
        vertices,
        triangles,
    })
}

fn ordered_edge(first: usize, second: usize) -> (usize, usize) {
    if first < second {
        (first, second)
    } else {
        (second, first)
    }
}

fn to_f64(point: [f32; 3]) -> [f64; 3] {
    point.map(f64::from)
}

fn add(first: [f64; 3], second: [f64; 3]) -> [f64; 3] {
    [
        first[0] + second[0],
        first[1] + second[1],
        first[2] + second[2],
    ]
}

fn scale(point: [f64; 3], factor: f64) -> [f64; 3] {
    [point[0] * factor, point[1] * factor, point[2] * factor]
}

fn add_scaled(target: &mut [f64; 3], point: [f32; 3], factor: f64) {
    for (value, component) in target.iter_mut().zip(point) {
        *value += f64::from(component) * factor;
    }
}

fn blend(points: &[([f32; 3], f64)]) -> [f32; 3] {
    let mut result = [0.0; 3];
    for (point, weight) in points {
        add_scaled(&mut result, *point, *weight);
    }
    result.map(|component| component as f32)
}

fn to_f32(point: [f64; 3], vertex: usize) -> Result<[f32; 3], LoopSubdivisionError> {
    let converted = point.map(|component| component as f32);
    if converted.iter().any(|component| !component.is_finite()) {
        return Err(LoopSubdivisionError::NonFiniteResult { vertex });
    }
    Ok(converted)
}
