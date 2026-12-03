//! 精确 B-Rep 到统一交换网格的单向适配。

extern crate alloc;

use alloc::{format, vec::Vec};
use rcmg_topo::{BRepTopology, FaceId, TessellationError, TessellationOptions, tessellate_brep};

use super::{ExchangeMesh, ExchangeSubmesh, MeshExchangeMetadata, MeshLengthUnit};

/// 按明确弦高预算把精确 B-Rep 转换为派生交换网格。
pub fn exchange_mesh_from_brep(
    topology: &BRepTopology,
    options: TessellationOptions,
    name: &str,
    unit: MeshLengthUnit,
) -> Result<ExchangeMesh, TessellationError> {
    let tessellation = tessellate_brep(topology, options)?;
    let mut indices = Vec::with_capacity(tessellation.triangles.len() * 3);
    for triangle in &tessellation.triangles {
        for &index in triangle { indices.push(index as u32); }
    }
    Ok(ExchangeMesh {
        name: name.into(),
        positions: tessellation.vertices,
        indices,
        submeshes: face_submeshes(&tessellation.triangle_faces),
        metadata: MeshExchangeMetadata {
            unit,
            max_geometric_error: Some(options.chord_tolerance),
            source_name: Some(name.into()),
            ..MeshExchangeMetadata::default()
        },
        ..ExchangeMesh::default()
    })
}

fn face_submeshes(faces: &[FaceId]) -> Vec<ExchangeSubmesh> {
    let mut result = Vec::new();
    let Some(&first) = faces.first() else { return result };
    let mut face = first;
    let mut start = 0_usize;
    for (triangle, &next) in faces.iter().enumerate().skip(1) {
        if next != face {
            result.push(submesh(face, start, triangle));
            face = next;
            start = triangle;
        }
    }
    result.push(submesh(face, start, faces.len()));
    result
}

fn submesh(face: FaceId, start_triangle: usize, end_triangle: usize) -> ExchangeSubmesh {
    ExchangeSubmesh {
        name: format!("face_{}", face.0),
        index_start: (start_triangle * 3) as u32,
        index_count: ((end_triangle - start_triangle) * 3) as u32,
        material: None,
    }
}
