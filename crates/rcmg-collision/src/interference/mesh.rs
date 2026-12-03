use alloc::{collections::BTreeSet, vec::Vec};

use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use super::SpatialAnalysisError;

/// 经过索引和有限值校验的借用网格视图。
pub(super) struct MeshView<'a> {
    vertices: &'a [XYZ],
    indices: &'a [u32],
}

impl<'a> MeshView<'a> {
    pub(super) fn validate(
        mesh: u8,
        vertices: &'a [XYZ],
        indices: &'a [u32],
    ) -> Result<Self, SpatialAnalysisError> {
        if !indices.len().is_multiple_of(3) {
            return Err(SpatialAnalysisError::InvalidIndexCount {
                mesh,
                index_count: indices.len(),
            });
        }
        for (vertex, point) in vertices.iter().enumerate() {
            if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
                return Err(SpatialAnalysisError::NonFiniteVertex { mesh, vertex });
            }
        }
        for (offset, index) in indices.iter().copied().enumerate() {
            if index as usize >= vertices.len() {
                return Err(SpatialAnalysisError::VertexIndexOutOfBounds {
                    mesh,
                    triangle: offset / 3,
                    index,
                    vertex_count: vertices.len(),
                });
            }
        }
        Ok(Self { vertices, indices })
    }

    pub(super) fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    pub(super) fn triangle(&self, triangle: usize) -> [XYZ; 3] {
        let offset = triangle * 3;
        [
            self.vertices[self.indices[offset] as usize],
            self.vertices[self.indices[offset + 1] as usize],
            self.vertices[self.indices[offset + 2] as usize],
        ]
    }

    pub(super) fn triangle_bounds(&self) -> Vec<(usize, AABB)> {
        (0..self.triangle_count())
            .map(|triangle| (triangle, AABB::from_points(&self.triangle(triangle))))
            .collect()
    }

    pub(super) fn referenced_points(&self) -> Vec<(usize, XYZ)> {
        self.indices
            .iter()
            .map(|index| *index as usize)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|index| (index, self.vertices[index]))
            .collect()
    }
}
