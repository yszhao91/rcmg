//! 传统半边输入的细分算法适配。

use super::{
    LoopSubdivisionError, LoopSubdivisionLimits, LoopSubdivisionOptions, subdivide_loop_triangles,
};
use crate::halfedge::{Face, Halfedge, HalfedgeMesh};
use crate::simplification::IndexedTriangleMesh;
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XYZ;

/// Loop 细分
///
/// 对既有半边网格执行一轮经过拓扑校验的 Loop 细分。
///
/// # 示例
///
/// ```
/// use rcmg_mesh::subdivision::loop_subdivide;
/// use rcmg_mesh::halfedge::HalfedgeMesh;
/// use rcmg_mesh::LoopSubdivisionLimits;
/// use rcmg_core::XYZ;
///
/// let mut mesh = HalfedgeMesh::new();
/// let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
/// let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
/// let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));
/// mesh.add_face(&[v0, v1, v2]);
///
/// let subdivided = loop_subdivide(&mesh, LoopSubdivisionLimits::default()).unwrap();
/// assert!(subdivided.vertices.len() > mesh.vertices.len());
/// ```
/// 按调用方预算校验半边输入，并执行一轮 Loop 细分。
pub fn loop_subdivide(
    mesh: &HalfedgeMesh,
    limits: LoopSubdivisionLimits,
) -> Result<HalfedgeMesh, LoopSubdivisionError> {
    super::checked_loop::validate_input_limits(mesh.vertices.len(), mesh.faces.len(), limits)?;
    let expected_halfedges = mesh
        .faces
        .len()
        .checked_mul(3)
        .ok_or(LoopSubdivisionError::SizeOverflow)?;
    if mesh.halfedges.len() < expected_halfedges {
        return Err(LoopSubdivisionError::InvalidHalfedgeTopology);
    }
    let vertices = mesh
        .vertices
        .iter()
        .map(|vertex| [vertex.position.x, vertex.position.y, vertex.position.z])
        .collect();
    let mut triangles = Vec::with_capacity(mesh.faces.len());
    for (face_index, face) in mesh.faces.iter().enumerate() {
        let mut current = face.halfedge;
        let mut indices = [0; 3];
        for (slot, index) in indices.iter_mut().enumerate() {
            if slot > 0 && current == face.halfedge {
                return Err(LoopSubdivisionError::NonTriangleFace {
                    face: face_index,
                    vertex_count: slot,
                });
            }
            let halfedge = mesh
                .halfedges
                .get(current)
                .ok_or(LoopSubdivisionError::InvalidHalfedgeTopology)?;
            if halfedge.face != Some(face_index) || halfedge.vertex >= mesh.vertices.len() {
                return Err(LoopSubdivisionError::InvalidHalfedgeTopology);
            }
            *index = halfedge.vertex;
            current = halfedge
                .next
                .ok_or(LoopSubdivisionError::InvalidHalfedgeTopology)?;
        }
        if current != face.halfedge {
            return Err(LoopSubdivisionError::NonTriangleFace {
                face: face_index,
                vertex_count: 4,
            });
        }
        triangles.push(indices);
    }
    if mesh.halfedges.len() != expected_halfedges {
        return Err(LoopSubdivisionError::InvalidHalfedgeTopology);
    }
    let result = subdivide_loop_triangles(
        &IndexedTriangleMesh {
            vertices,
            triangles,
        },
        LoopSubdivisionOptions { iterations: 1 },
        limits,
    )?;
    Ok(build_halfedge_mesh(
        result.mesh.vertices,
        result.mesh.triangles,
    ))
}

pub(super) fn build_halfedge_mesh<F: AsRef<[usize]>>(
    vertices: Vec<[f32; 3]>,
    faces: impl IntoIterator<Item = F>,
) -> HalfedgeMesh {
    let mut output = HalfedgeMesh::new();
    for [x, y, z] in vertices {
        output.add_vertex(XYZ::new(x, y, z));
    }
    let mut open_halfedges = BTreeMap::new();
    for indices in faces {
        let triangle = indices.as_ref();
        let count = triangle.len();
        let face = output.faces.len();
        let first_halfedge = output.halfedges.len();
        for slot in 0..count {
            let from = triangle[slot];
            let to = triangle[(slot + 1) % count];
            let halfedge = first_halfedge + slot;
            output.halfedges.push(Halfedge {
                vertex: from,
                twin: None,
                next: Some(first_halfedge + (slot + 1) % count),
                prev: Some(first_halfedge + (slot + count - 1) % count),
                face: Some(face),
            });
            if output.vertices[from].halfedge.is_none() {
                output.vertices[from].halfedge = Some(halfedge);
            }
            if let Some(twin) = open_halfedges.remove(&(to, from)) {
                output.halfedges[halfedge].twin = Some(twin);
                output.halfedges[twin].twin = Some(halfedge);
            } else {
                open_halfedges.insert((from, to), halfedge);
            }
        }
        output.faces.push(Face::new(first_halfedge));
    }
    output
}
