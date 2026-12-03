//! 多边形面环校验及邻接；每条无向边仅有一个输出点。
use super::{CatmullClarkError as Error, IndexedPolygonMesh};
use crate::subdivision::vertex_links::{add_link, validate_vertex_links};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};

pub(super) struct Edge {
    pub(super) faces: [Option<usize>; 2],
    pub(super) output: usize,
    forward: bool,
}

pub(super) struct Topology {
    pub(super) edges: BTreeMap<(usize, usize), Edge>,
    pub(super) neighbors: Vec<BTreeSet<usize>>,
    pub(super) vertex_faces: Vec<Vec<usize>>,
    pub(super) boundary: Vec<Vec<usize>>,
}

pub(super) fn ordered(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
}

pub(super) fn build(mesh: &IndexedPolygonMesh) -> Result<Topology, Error> {
    for (vertex, position) in mesh.vertices.iter().enumerate() {
        if position.iter().any(|v| !v.is_finite()) {
            return Err(Error::NonFiniteVertex { vertex });
        }
    }
    let mut edges = BTreeMap::<(usize, usize), Edge>::new();
    let mut neighbors = vec![BTreeSet::new(); mesh.vertices.len()];
    let mut vertex_faces = vec![Vec::new(); mesh.vertices.len()];
    let mut links = vec![BTreeMap::new(); mesh.vertices.len()];
    let mut unique_faces = BTreeSet::new();
    for (face_index, face) in mesh.faces.iter().enumerate() {
        validate_face(mesh, face, face_index)?;
        if !unique_faces.insert(canonical(face)) {
            return Err(Error::InvalidFace { face: face_index });
        }
        for (slot, &from) in face.iter().enumerate() {
            let to = face[(slot + 1) % face.len()];
            let prev = face[(slot + face.len() - 1) % face.len()];
            add_link(&mut links, from, prev, to);
            neighbors[from].extend([prev, to]);
            vertex_faces[from].push(face_index);
            let key = ordered(from, to);
            match edges.get_mut(&key) {
                Some(edge) if edge.faces[1].is_none() && edge.forward != (from < to) => {
                    edge.faces[1] = Some(face_index);
                }
                Some(_) => {
                    return Err(Error::InvalidEdge {
                        first: key.0,
                        second: key.1,
                    });
                }
                None => {
                    edges.insert(
                        key,
                        Edge {
                            faces: [Some(face_index), None],
                            output: 0,
                            forward: from < to,
                        },
                    );
                }
            }
        }
    }
    // BTreeMap顺序与插入顺序不同；输出索引在此按同一遍历顺序统一编号。
    for (slot, edge) in edges.values_mut().enumerate() {
        edge.output = mesh
            .vertices
            .len()
            .checked_add(mesh.faces.len())
            .and_then(|v| v.checked_add(slot))
            .ok_or(Error::SizeOverflow)?;
    }
    let mut boundary = vec![Vec::new(); mesh.vertices.len()];
    for (&(a, b), edge) in &edges {
        if edge.faces[1].is_none() {
            boundary[a].push(b);
            boundary[b].push(a);
        }
    }
    validate_vertex_links(&links, &boundary)
        .map_err(|vertex| Error::NonManifoldVertex { vertex })?;
    Ok(Topology {
        edges,
        neighbors,
        vertex_faces,
        boundary,
    })
}

fn canonical(face: &[usize]) -> Vec<usize> {
    let first = face.iter().enumerate().min_by_key(|(_, v)| *v).unwrap().0;
    let forward: Vec<_> = (0..face.len())
        .map(|i| face[(first + i) % face.len()])
        .collect();
    let reverse: Vec<_> = (0..face.len())
        .map(|i| face[(first + face.len() - i) % face.len()])
        .collect();
    forward.min(reverse)
}

fn validate_face(mesh: &IndexedPolygonMesh, face: &[usize], index: usize) -> Result<(), Error> {
    if face.len() < 3
        || face.iter().any(|&v| v >= mesh.vertices.len())
        || face.iter().copied().collect::<BTreeSet<_>>().len() != face.len()
    {
        return Err(Error::InvalidFace { face: index });
    }
    validate_area(mesh, face, index)
}

pub(super) fn validate_area(
    mesh: &IndexedPolygonMesh,
    face: &[usize],
    index: usize,
) -> Result<(), Error> {
    // 用f64的平移不变面积向量拒绝零面积环；这不构成全局自交认证。
    let origin = mesh.vertices[face[0]].map(f64::from);
    let mut area = [0.0; 3];
    for i in 1..face.len() - 1 {
        let a = mesh.vertices[face[i]].map(f64::from);
        let b = mesh.vertices[face[i + 1]].map(f64::from);
        let a = core::array::from_fn::<_, 3, _>(|j| a[j] - origin[j]);
        let b = core::array::from_fn::<_, 3, _>(|j| b[j] - origin[j]);
        area[0] += a[1] * b[2] - a[2] * b[1];
        area[1] += a[2] * b[0] - a[0] * b[2];
        area[2] += a[0] * b[1] - a[1] * b[0];
    }
    if area == [0.0; 3] {
        return Err(Error::InvalidFace { face: index });
    }
    Ok(())
}
