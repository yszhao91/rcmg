//! 单级局部权重；f64累加，输入不变，输出统一经有限值检查。
use super::topology::{Topology, ordered};
use super::{CatmullClarkError as Error, IndexedPolygonMesh};
use alloc::{vec, vec::Vec};

pub(super) fn subdivide(
    mesh: &IndexedPolygonMesh,
    topology: &Topology,
    vertices: usize,
    faces: usize,
) -> Result<IndexedPolygonMesh, Error> {
    let points: Vec<[f64; 3]> = mesh.vertices.iter().map(|p| p.map(f64::from)).collect();
    let centers: Vec<[f64; 3]> = mesh
        .faces
        .iter()
        .map(|face| {
            let mut sum = [0.0; 3];
            for &v in face {
                for axis in 0..3 {
                    sum[axis] += points[v][axis];
                }
            }
            sum.map(|v| v / face.len() as f64)
        })
        .collect();
    let mut output = Vec::with_capacity(vertices);
    for (vertex, p) in points.iter().enumerate() {
        let boundary = &topology.boundary[vertex];
        let adjacent = &topology.vertex_faces[vertex];
        let value = if boundary.len() == 2 {
            core::array::from_fn(|axis| {
                0.75 * p[axis] + 0.125 * (points[boundary[0]][axis] + points[boundary[1]][axis])
            })
        } else if adjacent.is_empty() {
            *p
        } else {
            let n = adjacent.len() as f64;
            // (F + 2R + (n-3)P)/n；每条邻边只参与一次。
            core::array::from_fn(|axis| {
                let f = adjacent.iter().map(|&i| centers[i][axis]).sum::<f64>() / n;
                let r = topology.neighbors[vertex]
                    .iter()
                    .map(|&i| (p[axis] + points[i][axis]) * 0.5)
                    .sum::<f64>()
                    / n;
                (f + 2.0 * r + (n - 3.0) * p[axis]) / n
            })
        };
        push(&mut output, value)?;
    }
    for &center in &centers {
        push(&mut output, center)?;
    }
    for (&(a, b), edge) in &topology.edges {
        let value = match edge.faces {
            [Some(f), Some(g)] => core::array::from_fn(|axis| {
                (points[a][axis] + points[b][axis] + centers[f][axis] + centers[g][axis]) * 0.25
            }),
            _ => core::array::from_fn(|axis| (points[a][axis] + points[b][axis]) * 0.5),
        };
        push(&mut output, value)?;
    }
    let mut output_faces = Vec::with_capacity(faces);
    for (index, face) in mesh.faces.iter().enumerate() {
        for (slot, &vertex) in face.iter().enumerate() {
            let next = face[(slot + 1) % face.len()];
            let prev = face[(slot + face.len() - 1) % face.len()];
            output_faces.push(vec![
                vertex,
                topology.edges[&ordered(vertex, next)].output,
                mesh.vertices.len() + index,
                topology.edges[&ordered(prev, vertex)].output,
            ]);
        }
    }
    Ok(IndexedPolygonMesh {
        vertices: output,
        faces: output_faces,
    })
}

fn push(vertices: &mut Vec<[f32; 3]>, point: [f64; 3]) -> Result<(), Error> {
    let value = point.map(|v| v as f32);
    if value.iter().any(|v| !v.is_finite()) {
        return Err(Error::NonFiniteVertex {
            vertex: vertices.len(),
        });
    }
    vertices.push(value);
    Ok(())
}
