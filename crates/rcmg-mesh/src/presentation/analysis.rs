//! 原唯一显示分析正文；仅静态选择焊接与法线标量。
use super::normals::{PresentationScalar, output, unit, weighted};
use super::topology::{order, orient_triangles, triangle_edges};
use super::validation::validate;
use super::{MeshPresentation, MeshPresentationError, MeshPresentationOptions};
use crate::{IndexedTriangleMesh, simplification::weld::WeldPolicy};
use alloc::{collections::BTreeMap, vec, vec::Vec};
use rcmg_core::XYZ;
pub(super) fn build<S: PresentationScalar, P: WeldPolicy>(
    mesh: &IndexedTriangleMesh,
    options: MeshPresentationOptions,
) -> Result<MeshPresentation, MeshPresentationError> {
    validate(mesh, options)?;
    let welded_result =
        crate::simplification::weld::weld_with_remap_for::<P>(mesh, options.weld_tolerance)
            .ok_or(MeshPresentationError::InvalidMesh)?;
    let source_to_welded = welded_result.source_to_welded;
    let triangle_sources = welded_result.triangle_sources;
    if S::SOURCE && triangle_sources.len() != mesh.triangles.len() {
        return Err(MeshPresentationError::InvalidMesh);
    }
    let welded = IndexedTriangleMesh {
        vertices: welded_result
            .points
            .into_iter()
            .map(|point| point.map(|value| value as f32))
            .collect(),
        triangles: welded_result.triangles,
    };
    let oriented_welded = if options.repair_winding {
        orient_triangles(&welded)
    } else {
        welded.triangles.clone()
    };
    let weighted_normals = oriented_welded
        .iter()
        .map(|triangle| weighted::<S>(triangle.map(|index| welded.vertices[index])))
        .collect::<Option<Vec<_>>>()
        .ok_or(MeshPresentationError::InvalidMesh)?;
    let normals = weighted_normals
        .iter()
        .copied()
        .map(unit::<S>)
        .collect::<Option<Vec<_>>>()
        .ok_or(MeshPresentationError::InvalidMesh)?;
    let mut vertex_faces = vec![Vec::new(); welded.vertices.len()];
    let mut incidences = BTreeMap::<(usize, usize), Vec<usize>>::new();
    for (face, triangle) in oriented_welded.iter().enumerate() {
        for vertex in triangle {
            vertex_faces[*vertex].push(face);
        }
        for edge in triangle_edges(*triangle) {
            incidences.entry(order(edge)).or_default().push(face);
        }
    }
    let smooth_cosine = S::from_f32(options.smooth_angle_degrees.to_radians().cos());
    let corner_normals = oriented_welded
        .iter()
        .enumerate()
        .map(|(face, triangle)| {
            triangle.map(|vertex| {
                let sum = vertex_faces[vertex]
                    .iter()
                    .copied()
                    .filter(|adjacent| normals[face].dot(normals[*adjacent]) >= smooth_cosine)
                    .fold(XYZ::<S>::ZERO, |sum, adjacent| {
                        sum + weighted_normals[adjacent]
                    });
                output(unit(sum).unwrap_or(normals[face]))
            })
        })
        .collect();
    let feature_cosine = S::from_f32(options.feature_angle_degrees.to_radians().cos());
    let feature_edges = incidences
        .into_iter()
        .filter_map(|(edge, faces)| {
            if faces.len() == 2 && normals[faces[0]].dot(normals[faces[1]]) > feature_cosine {
                return None;
            }
            let source_triangle = mesh.triangles[triangle_sources[faces[0]]];
            let source_left = source_triangle
                .into_iter()
                .find(|source| source_to_welded[*source] == edge.0)?;
            let source_right = source_triangle
                .into_iter()
                .find(|source| source_to_welded[*source] == edge.1)?;
            let source_edge = order((source_left, source_right));
            Some([source_edge.0, source_edge.1])
        })
        .collect();
    let oriented_triangles = triangle_sources
        .iter()
        .copied()
        .zip(oriented_welded.iter().zip(&welded.triangles))
        .map(|(source, (oriented, original))| {
            let mut triangle = mesh.triangles[source];
            if options.repair_winding && oriented[1] == original[2] && oriented[2] == original[1] {
                triangle.swap(1, 2);
            }
            triangle
        })
        .collect();
    Ok(MeshPresentation {
        vertices: mesh.vertices.clone(),
        oriented_triangles,
        triangle_sources,
        corner_normals,
        feature_edges,
    })
}
