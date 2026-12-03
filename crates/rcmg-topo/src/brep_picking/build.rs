//! B-Rep 拾取派生几何与空间索引构建。

use alloc::vec::Vec;

use rcmg_spatial::{
    AdaptiveBoundsIndex, AdaptiveBoundsOptions, SpatialOptimizationPriority, SpatialWorkloadProfile,
};

use super::{BRepPickError, BRepPickGeometry, BRepPickIndex, BRepPickOptions, bounds};
use crate::{
    BRepTopology, EdgeId, FaceId,
    tessellation::{TessellationOptions, tessellate_edge, tessellate_face},
};

impl BRepPickIndex {
    /// 从精确拓扑构建三级候选索引和误差受控派生几何。
    pub fn build(topology: &BRepTopology, options: BRepPickOptions) -> Result<Self, BRepPickError> {
        validate_options(options)?;
        let tessellation = TessellationOptions {
            chord_tolerance: options.chord_tolerance,
            ..Default::default()
        };
        let vertices = topology
            .vertices
            .iter()
            .map(|vertex| vertex.point)
            .collect::<Vec<_>>();
        let edge_polylines = (0..topology.edges.len())
            .map(|id| {
                tessellate_edge(topology, EdgeId(id), tessellation)
                    .map_err(BRepPickError::Tessellation)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let face_triangles = (0..topology.faces.len())
            .map(|id| {
                tessellate_face(topology, FaceId(id), tessellation)
                    .map_err(BRepPickError::Tessellation)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::build_from_geometry(
            BRepPickGeometry {
                vertices,
                edge_polylines,
                face_triangles,
            },
            options,
        )
    }

    /// 复用已有误差受控派生几何，仅建立拾取空间索引。
    pub fn build_from_geometry(
        geometry: BRepPickGeometry,
        options: BRepPickOptions,
    ) -> Result<Self, BRepPickError> {
        validate_options(options)?;
        validate_geometry(&geometry)?;
        let primitive_count =
            geometry.vertices.len() + geometry.edge_polylines.len() + geometry.face_triangles.len();
        let profile = SpatialWorkloadProfile::static_bounds_ray(
            primitive_count,
            SpatialOptimizationPriority::QueryQuality,
        );
        AdaptiveBoundsIndex::<usize>::select_plan(profile).map_err(BRepPickError::Spatial)?;

        let vertex_entries = geometry
            .vertices
            .iter()
            .enumerate()
            .filter_map(|(id, point)| {
                bounds([*point], options.maximum_vertex_tolerance).map(|bounds| (id, bounds))
            })
            .collect::<Vec<_>>();
        let edge_entries = geometry
            .edge_polylines
            .iter()
            .enumerate()
            .filter_map(|(id, polyline)| {
                bounds(polyline.iter().copied(), options.maximum_edge_tolerance)
                    .map(|bounds| (id, bounds))
            })
            .collect::<Vec<_>>();
        let face_entries = geometry
            .face_triangles
            .iter()
            .enumerate()
            .filter_map(|(id, triangles)| {
                bounds(triangles.iter().flatten().copied(), 0.0).map(|bounds| (id, bounds))
            })
            .collect::<Vec<_>>();
        let model_bounds = bounds(
            geometry
                .vertices
                .iter()
                .copied()
                .chain(geometry.edge_polylines.iter().flatten().copied())
                .chain(geometry.face_triangles.iter().flatten().flatten().copied()),
            0.0,
        );

        Ok(Self {
            model_bounds,
            vertices: geometry.vertices,
            edge_polylines: geometry.edge_polylines,
            face_triangles: geometry.face_triangles,
            vertex_index: build_index(vertex_entries)?,
            edge_index: build_index(edge_entries)?,
            face_index: build_index(face_entries)?,
            options,
        })
    }
}

fn build_index(
    entries: Vec<(usize, rcmg_geometry::AABB)>,
) -> Result<Option<AdaptiveBoundsIndex<usize>>, BRepPickError> {
    if entries.is_empty() {
        return Ok(None);
    }
    let profile = SpatialWorkloadProfile::static_bounds_ray(
        entries.len(),
        SpatialOptimizationPriority::QueryQuality,
    );
    AdaptiveBoundsIndex::build(profile, entries, AdaptiveBoundsOptions::default())
        .map(Some)
        .map_err(BRepPickError::Spatial)
}

fn validate_options(options: BRepPickOptions) -> Result<(), BRepPickError> {
    if !options.chord_tolerance.is_finite()
        || options.chord_tolerance <= 0.0
        || !options.maximum_vertex_tolerance.is_finite()
        || options.maximum_vertex_tolerance < 0.0
        || !options.maximum_edge_tolerance.is_finite()
        || options.maximum_edge_tolerance < 0.0
    {
        return Err(BRepPickError::InvalidInput("B-Rep 拾取构建参数非法"));
    }
    Ok(())
}

fn validate_geometry(geometry: &BRepPickGeometry) -> Result<(), BRepPickError> {
    let valid = geometry
        .vertices
        .iter()
        .chain(geometry.edge_polylines.iter().flatten())
        .chain(geometry.face_triangles.iter().flatten().flatten())
        .all(|point| point.x.is_finite() && point.y.is_finite() && point.z.is_finite());
    if !valid {
        return Err(BRepPickError::InvalidInput(
            "B-Rep 拾取派生几何包含非有限坐标",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BRepPickElement, BRepRayPickQuery};
    use rcmg_core::XYZ;

    #[test]
    fn derived_geometry_build_preserves_vertex_edge_and_face_ids() {
        let index = BRepPickIndex::build_from_geometry(
            BRepPickGeometry {
                vertices: vec![XYZ::new(0.0, 0.0, 0.0)],
                edge_polylines: vec![vec![XYZ::new(-1.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)]],
                face_triangles: vec![vec![[
                    XYZ::new(-1.0, -1.0, 1.0),
                    XYZ::new(1.0, -1.0, 1.0),
                    XYZ::new(0.0, 1.0, 1.0),
                ]]],
            },
            BRepPickOptions {
                chord_tolerance: 0.01,
                maximum_vertex_tolerance: 0.25,
                maximum_edge_tolerance: 0.25,
            },
        )
        .expect("已有派生几何应能直接建立拾取索引");

        let hits = index
            .query_ray(BRepRayPickQuery {
                origin: XYZ::new(0.0, 0.0, -2.0),
                direction: XYZ::new(0.0, 0.0, 1.0),
                maximum_distance: 4.0,
                vertex_tolerance: 0.1,
                edge_tolerance: 0.1,
            })
            .expect("派生几何索引应支持完整射线查询");
        let elements = hits.into_iter().map(|hit| hit.element).collect::<Vec<_>>();
        assert!(elements.contains(&BRepPickElement::Vertex(crate::VertexId(0))));
        assert!(elements.contains(&BRepPickElement::Edge(crate::EdgeId(0))));
        assert!(elements.contains(&BRepPickElement::Face(crate::FaceId(0))));
    }

    #[test]
    fn derived_geometry_rejects_non_finite_coordinates() {
        let error = BRepPickIndex::build_from_geometry(
            BRepPickGeometry {
                vertices: vec![XYZ::new(f32::NAN, 0.0, 0.0)],
                ..BRepPickGeometry::default()
            },
            BRepPickOptions::default(),
        )
        .expect_err("非有限派生坐标必须被拒绝");
        assert!(matches!(error, BRepPickError::InvalidInput(_)));
    }
}
