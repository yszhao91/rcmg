//! 删除面 patch 的邻接与连通分量分析。

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::vec::Vec;

use rcmg_topo::{BRepTopology, EdgeId, FaceId, SurfaceGeometry};

use super::boundary::trace_boundary_loops;
use super::model::{
    ExactDeleteFaceAnalysisError, ExactDeleteFaceBoundaryEdge, ExactDeleteFacePatchAnalysis,
    ExactDeleteFaceSupportKind,
};

/// 对一个目标外壳中的删除面 patch 执行确定性拓扑分析。
pub fn analyze_delete_face_patch(
    topology: &BRepTopology,
    solid_index: usize,
    deleted_faces: &[FaceId],
) -> Result<ExactDeleteFacePatchAnalysis, ExactDeleteFaceAnalysisError> {
    if deleted_faces.is_empty() {
        return Err(ExactDeleteFaceAnalysisError::InvalidInput);
    }
    topology
        .validate()
        .map_err(|_| ExactDeleteFaceAnalysisError::InvalidTopology)?;
    let solid = topology
        .solids
        .get(solid_index)
        .ok_or(ExactDeleteFaceAnalysisError::InvalidInput)?;
    let shell = topology
        .shells
        .get(solid.outer_shell.0)
        .ok_or(ExactDeleteFaceAnalysisError::InvalidTopology)?;
    let shell_faces = shell.faces.iter().copied().collect::<BTreeSet<_>>();
    let mut selected = BTreeSet::new();
    for face in deleted_faces {
        if !shell_faces.contains(face) {
            return Err(ExactDeleteFaceAnalysisError::FaceOutsideTargetShell(*face));
        }
        if !selected.insert(*face) {
            return Err(ExactDeleteFaceAnalysisError::DuplicateFace(*face));
        }
    }
    if selected.len() == shell_faces.len() {
        return Err(ExactDeleteFaceAnalysisError::MissingRetainedFace);
    }

    let incidence = edge_face_incidence(topology, &shell.faces)?;
    if let Some((edge, _)) = incidence.iter().find(|(_, faces)| faces.len() != 2) {
        return Err(ExactDeleteFaceAnalysisError::NonManifoldEdge(*edge));
    }
    let mut interior_edges = Vec::new();
    let mut boundary_edges = Vec::new();
    for (edge, faces) in &incidence {
        let selected_faces = faces
            .iter()
            .copied()
            .filter(|face| selected.contains(face))
            .collect::<Vec<_>>();
        if selected_faces.is_empty() {
            continue;
        }
        let retained_faces = faces
            .iter()
            .copied()
            .filter(|face| !selected.contains(face))
            .collect::<Vec<_>>();
        if retained_faces.is_empty() {
            interior_edges.push(*edge);
        } else {
            boundary_edges.push(ExactDeleteFaceBoundaryEdge {
                edge: *edge,
                selected_faces,
                retained_faces,
            });
        }
    }
    let components = selected_components(&selected, &incidence);
    for component in &components {
        if !boundary_edges.iter().any(|edge| {
            edge.selected_faces
                .iter()
                .any(|face| component.contains(face))
        }) {
            return Err(ExactDeleteFaceAnalysisError::MissingComponentBoundary(
                component[0],
            ));
        }
    }
    let boundary_loops = trace_boundary_loops(topology, &boundary_edges)?;
    let retained_neighbor_faces = boundary_edges
        .iter()
        .flat_map(|edge| edge.retained_faces.iter().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if retained_neighbor_faces.is_empty() {
        return Err(ExactDeleteFaceAnalysisError::MissingRetainedFace);
    }
    let retained_support_kinds = retained_neighbor_faces
        .iter()
        .map(|face| {
            topology
                .faces
                .get(face.0)
                .map(|value| support_kind(&value.surface))
                .ok_or(ExactDeleteFaceAnalysisError::InvalidTopology)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let selected_support_kinds = selected
        .iter()
        .map(|face| {
            topology
                .faces
                .get(face.0)
                .map(|value| support_kind(&value.surface))
                .ok_or(ExactDeleteFaceAnalysisError::InvalidTopology)
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(ExactDeleteFacePatchAnalysis {
        selected_components: components,
        selected_interior_edges: interior_edges,
        boundary_edges,
        boundary_loops,
        retained_neighbor_faces,
        selected_support_kinds,
        retained_support_kinds,
    })
}

fn edge_face_incidence(
    topology: &BRepTopology,
    faces: &[FaceId],
) -> Result<BTreeMap<EdgeId, Vec<FaceId>>, ExactDeleteFaceAnalysisError> {
    let mut incidence = BTreeMap::<EdgeId, Vec<FaceId>>::new();
    for face_id in faces {
        let face = topology
            .faces
            .get(face_id.0)
            .ok_or(ExactDeleteFaceAnalysisError::InvalidTopology)?;
        for loop_id in core::iter::once(&face.outer_loop).chain(face.inner_loops.iter()) {
            let boundary = topology
                .loops
                .get(loop_id.0)
                .ok_or(ExactDeleteFaceAnalysisError::InvalidTopology)?;
            for oriented in &boundary.edges {
                let faces = incidence.entry(oriented.edge_id).or_default();
                if !faces.contains(face_id) {
                    faces.push(*face_id);
                }
            }
        }
    }
    Ok(incidence)
}

fn selected_components(
    selected: &BTreeSet<FaceId>,
    incidence: &BTreeMap<EdgeId, Vec<FaceId>>,
) -> Vec<Vec<FaceId>> {
    let mut adjacency = BTreeMap::<FaceId, BTreeSet<FaceId>>::new();
    for face in selected {
        adjacency.entry(*face).or_default();
    }
    for faces in incidence.values() {
        let local = faces
            .iter()
            .copied()
            .filter(|face| selected.contains(face))
            .collect::<Vec<_>>();
        for first in &local {
            for second in &local {
                if first != second {
                    adjacency.entry(*first).or_default().insert(*second);
                }
            }
        }
    }
    let mut unseen = selected.clone();
    let mut output = Vec::new();
    while let Some(start) = unseen.pop_first() {
        let mut queue = VecDeque::from([start]);
        let mut component = Vec::new();
        while let Some(face) = queue.pop_front() {
            component.push(face);
            for neighbor in &adjacency[&face] {
                if unseen.remove(neighbor) {
                    queue.push_back(*neighbor);
                }
            }
        }
        component.sort();
        output.push(component);
    }
    output
}

fn support_kind(surface: &SurfaceGeometry) -> ExactDeleteFaceSupportKind {
    match surface {
        SurfaceGeometry::Plane(_) => ExactDeleteFaceSupportKind::Plane,
        SurfaceGeometry::Cylinder(_) => ExactDeleteFaceSupportKind::Cylinder,
        SurfaceGeometry::Cone(_) => ExactDeleteFaceSupportKind::Cone,
        SurfaceGeometry::Sphere(_) => ExactDeleteFaceSupportKind::Sphere,
        SurfaceGeometry::Torus(_) => ExactDeleteFaceSupportKind::Torus,
        _ => ExactDeleteFaceSupportKind::General,
    }
}
