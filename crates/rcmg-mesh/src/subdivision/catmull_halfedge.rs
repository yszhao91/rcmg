//! 原半边API仅转换表示；权重、拓扑和预算由唯一Catmull–Clark内核拥有。
use super::{
    CatmullClarkError as Error, CatmullClarkLimits, CatmullClarkOptions, IndexedPolygonMesh,
    subdivide_catmull_clark,
};
use crate::halfedge::HalfedgeMesh;
use alloc::{vec, vec::Vec};

/// 保留原无预算入口及面点优先的输出顺序。
///
/// # Panics
/// 输入拓扑损坏或不构成定向二流形时失败；新代码使用显式预算的checked入口。
pub fn catmull_clark_subdivide(mesh: &HalfedgeMesh) -> HalfedgeMesh {
    catmull_clark_subdivide_checked(mesh, super::catmull_clark::legacy_limits())
        .expect("Catmull-Clark输入必须是合法定向流形")
}

/// 对原半边表示施加输入/输出预算，重建结果时按边表配对，避免add_face全表扫描。
pub fn catmull_clark_subdivide_checked(
    mesh: &HalfedgeMesh,
    limits: CatmullClarkLimits,
) -> Result<HalfedgeMesh, Error> {
    use super::CatmullClarkBudget::*;
    for (resource, requested, maximum) in [
        (
            InputVertices,
            mesh.vertices.len(),
            limits.max_input_vertices,
        ),
        (InputFaces, mesh.faces.len(), limits.max_input_faces),
        (InputCorners, mesh.halfedges.len(), limits.max_input_corners),
    ] {
        if requested > maximum {
            return Err(Error::BudgetExceeded {
                resource,
                requested,
                maximum,
            });
        }
    }
    let mut faces = Vec::with_capacity(mesh.faces.len());
    let mut visited = vec![false; mesh.halfedges.len()];
    for (index, face) in mesh.faces.iter().enumerate() {
        let mut ring = Vec::new();
        let mut current = face.halfedge;
        loop {
            let edge = mesh
                .halfedges
                .get(current)
                .ok_or(Error::InvalidHalfedgeTopology)?;
            if visited[current] || edge.face != Some(index) {
                return Err(Error::InvalidHalfedgeTopology);
            }
            visited[current] = true;
            ring.push(edge.vertex);
            let next = edge.next.ok_or(Error::InvalidHalfedgeTopology)?;
            if mesh.halfedges.get(next).and_then(|e| e.prev) != Some(current) {
                return Err(Error::InvalidHalfedgeTopology);
            }
            current = next;
            if current == face.halfedge {
                break;
            }
        }
        faces.push(ring);
    }
    if visited.contains(&false) {
        return Err(Error::InvalidHalfedgeTopology);
    }
    let result = subdivide_catmull_clark(
        &IndexedPolygonMesh {
            vertices: mesh
                .vertices
                .iter()
                .map(|v| [v.position.x, v.position.y, v.position.z])
                .collect(),
            faces,
        },
        CatmullClarkOptions { iterations: 1 },
        limits,
    )?;
    // 原入口把面点放在最前面；只调整表示顺序，不重新实现几何权重。
    let nv = mesh.vertices.len();
    let nf = mesh.faces.len();
    let ne = result.mesh.vertices.len() - nv - nf;
    let remap = |i: usize| {
        if i < nv { nf + ne + i } else { i - nv }
    };
    let vertices = result.mesh.vertices[nv..]
        .iter()
        .chain(&result.mesh.vertices[..nv])
        .copied()
        .collect();
    let faces: Vec<Vec<usize>> = result
        .mesh
        .faces
        .into_iter()
        .map(|face| face.into_iter().map(remap).collect())
        .collect();
    Ok(super::algorithms::build_halfedge_mesh(vertices, faces))
}
