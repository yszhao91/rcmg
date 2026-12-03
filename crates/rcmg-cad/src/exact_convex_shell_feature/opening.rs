//! 抽壳联合开口边界提取与侧壁重建。

extern crate alloc;

use alloc::{format, vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, EdgeId, FaceId};

use crate::{
    ExactConvexFace, ExactConvexSolid, ExactFeatureError, ExactFeatureKernelResult,
    ExactResolvedSubshape, ExactSewingFace, ExactSubshapeEvolution, ExactSubshapeReference,
    brep_from_planar_faces,
};

use super::{kernel, kernel_display};

#[derive(Clone, Copy)]
struct OpeningBoundaryEdge {
    edge_id: EdgeId,
    owner_face: FaceId,
    occurrences: usize,
}

pub(super) fn open_shell(
    input: &BRepTopology,
    outer: &ExactConvexSolid,
    cavity: &ExactConvexSolid,
    removed_faces: &[FaceId],
    tolerance: f32,
) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
    let removed_sources = removed_faces
        .iter()
        .map(|face| format!("feature-input/face/{}", face.0))
        .collect::<Vec<_>>();
    let is_removed = |face: &ExactConvexFace| {
        removed_sources
            .iter()
            .any(|source| face.source_names.contains(source))
    };
    let mut faces = outer
        .faces
        .iter()
        .filter(|face| !is_removed(face))
        .map(|face| ExactSewingFace {
            source_names: face.source_names.clone(),
            boundary: face.boundary.vertices.clone(),
        })
        .collect::<Vec<_>>();
    faces.extend(
        cavity
            .faces
            .iter()
            .filter(|face| !is_removed(face))
            .map(|face| {
                let mut boundary = face.boundary.vertices.clone();
                boundary.reverse();
                ExactSewingFace {
                    source_names: face.source_names.clone(),
                    boundary,
                }
            }),
    );

    for boundary in opening_boundary(input, removed_faces)? {
        let source = format!("feature-input/face/{}", boundary.owner_face.0);
        let input_edge = input
            .edges
            .get(boundary.edge_id.0)
            .ok_or(ExactFeatureError::InvalidInput)?;
        let start = input
            .vertices
            .get(input_edge.start_vertex.0)
            .ok_or(ExactFeatureError::InvalidInput)?
            .point;
        let end = input
            .vertices
            .get(input_edge.end_vertex.0)
            .ok_or(ExactFeatureError::InvalidInput)?
            .point;
        let outer_edge = corresponding_segment(
            source_face(outer, &source, "SHELL_OUTER_OPENING")?,
            start,
            end,
        )?;
        let inner_edge = corresponding_segment(
            source_face(cavity, &source, "SHELL_INNER_OPENING")?,
            start,
            end,
        )?;
        faces.push(ExactSewingFace {
            source_names: vec![format!("feature/shell/wall/edge/{}", boundary.edge_id.0)],
            boundary: vec![outer_edge.0, outer_edge.1, inner_edge.1, inner_edge.0],
        });
    }

    let rebuilt = brep_from_planar_faces(&faces, tolerance)
        .map_err(|error| kernel_display("SHELL_OPEN_REBUILD", error))?;
    let modified = input
        .faces
        .iter()
        .map(|face| {
            let source = format!("feature-input/face/{}", face.id.0);
            let results = rebuilt
                .face_sources
                .iter()
                .enumerate()
                .filter(|(_, names)| names.contains(&source))
                .map(|(index, _)| {
                    ExactSubshapeReference::face(&rebuilt.topology, FaceId(index), tolerance)
                        .map_err(ExactFeatureError::Selection)
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(ExactSubshapeEvolution {
                source: ExactSubshapeReference::face(input, face.id, tolerance)
                    .map_err(ExactFeatureError::Selection)?,
                results,
            })
        })
        .collect::<Result<Vec<_>, ExactFeatureError>>()?;
    let generated = rebuilt
        .face_sources
        .iter()
        .enumerate()
        .filter(|(_, names)| {
            names
                .iter()
                .any(|name| name.starts_with("feature/shell/wall/"))
        })
        .map(|(index, _)| {
            ExactSubshapeReference::face(&rebuilt.topology, FaceId(index), tolerance)
                .map_err(ExactFeatureError::Selection)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let deleted = removed_faces
        .iter()
        .map(|face| {
            ExactSubshapeReference::face(input, *face, tolerance)
                .map_err(ExactFeatureError::Selection)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ExactFeatureKernelResult {
        topology: rebuilt.topology,
        modified,
        generated,
        deleted,
        diagnostics: Vec::new(),
        audit: None,
    })
}

pub(super) fn resolve_removed_faces(
    input: &BRepTopology,
    references: &[ExactSubshapeReference],
) -> Result<Vec<FaceId>, ExactFeatureError> {
    let mut result = Vec::with_capacity(references.len());
    for reference in references {
        let ExactResolvedSubshape::Face(face) = reference
            .resolve(input)
            .map_err(ExactFeatureError::Selection)?
        else {
            return Err(ExactFeatureError::InvalidInput);
        };
        if result.contains(&face) {
            return Err(kernel("SHELL_DUPLICATE_OPENING", "抽壳移除面包含重复项"));
        }
        result.push(face);
    }
    Ok(result)
}

fn opening_boundary(
    topology: &BRepTopology,
    removed_faces: &[FaceId],
) -> Result<Vec<OpeningBoundaryEdge>, ExactFeatureError> {
    let mut edges = Vec::<OpeningBoundaryEdge>::new();
    for face_id in removed_faces {
        let face = topology
            .faces
            .get(face_id.0)
            .ok_or(ExactFeatureError::InvalidInput)?;
        for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            let loop_item = topology
                .loops
                .get(loop_id.0)
                .ok_or(ExactFeatureError::InvalidInput)?;
            for occurrence in &loop_item.edges {
                if let Some(existing) = edges
                    .iter_mut()
                    .find(|item| item.edge_id == occurrence.edge_id)
                {
                    existing.occurrences += 1;
                } else {
                    edges.push(OpeningBoundaryEdge {
                        edge_id: occurrence.edge_id,
                        owner_face: *face_id,
                        occurrences: 1,
                    });
                }
            }
        }
    }
    if edges.iter().any(|edge| edge.occurrences > 2) {
        return Err(kernel(
            "SHELL_OPENING_NON_MANIFOLD",
            "联合开口边界包含非流形共享边",
        ));
    }
    let boundary = edges
        .into_iter()
        .filter(|edge| edge.occurrences == 1)
        .collect::<Vec<_>>();
    if boundary.is_empty() {
        return Err(kernel(
            "SHELL_OPENING_EMPTY",
            "移除面集合没有形成有效开口边界",
        ));
    }
    Ok(boundary)
}

fn source_face<'a>(
    solid: &'a ExactConvexSolid,
    source: &str,
    code: &str,
) -> Result<&'a ExactConvexFace, ExactFeatureError> {
    solid
        .faces
        .iter()
        .find(|face| face.source_names.iter().any(|name| name == source))
        .ok_or_else(|| kernel(code, "偏置边界缺少待移除开口面"))
}

fn corresponding_segment(
    face: &ExactConvexFace,
    source_start: XYZ<f32>,
    source_end: XYZ<f32>,
) -> Result<(XYZ<f32>, XYZ<f32>), ExactFeatureError> {
    let ring = &face.boundary.vertices;
    if ring.len() < 3 {
        return Err(kernel("SHELL_OPENING_TOPOLOGY", "偏置开口环少于三条边"));
    }
    let mut best = None;
    for index in 0..ring.len() {
        let first = ring[index];
        let second = ring[(index + 1) % ring.len()];
        let direct = (first - source_start).length() + (second - source_end).length();
        let reversed = (first - source_end).length() + (second - source_start).length();
        let candidate = if direct <= reversed {
            (direct, (first, second))
        } else {
            (reversed, (second, first))
        };
        if best.as_ref().is_none_or(|(score, _)| candidate.0 < *score) {
            best = Some(candidate);
        }
    }
    best.map(|(_, segment)| segment)
        .ok_or_else(|| kernel("SHELL_OPENING_TOPOLOGY", "无法匹配偏置开口边"))
}
