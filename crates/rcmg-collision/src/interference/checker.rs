use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_spatial::{
    AdaptiveBoundsIndex, AdaptiveBoundsOptions, SpatialOptimizationPriority, SpatialWorkloadProfile,
};

use crate::triangle::triangle_triangle_intersect;

use super::{InterferenceResult, SpatialAnalysisError, mesh::MeshView};

/// 使用自适应空间候选生成和精确三角形窄相的干涉检查器。
pub struct InterferenceChecker {
    tolerance: f32,
}

impl InterferenceChecker {
    pub fn new(tolerance: f32) -> Self {
        Self { tolerance }
    }

    pub fn check(
        &self,
        mesh1_vertices: &[XYZ],
        mesh1_indices: &[u32],
        mesh2_vertices: &[XYZ],
        mesh2_indices: &[u32],
    ) -> Result<InterferenceResult, SpatialAnalysisError> {
        if !self.tolerance.is_finite() || self.tolerance < 0.0 {
            return Err(SpatialAnalysisError::InvalidTolerance);
        }
        let mesh1 = MeshView::validate(1, mesh1_vertices, mesh1_indices)?;
        let mesh2 = MeshView::validate(2, mesh2_vertices, mesh2_indices)?;
        if mesh1.triangle_count() == 0 || mesh2.triangle_count() == 0 {
            return Ok(InterferenceResult::separated());
        }

        let profile = SpatialWorkloadProfile::static_bounds_overlap(
            mesh2.triangle_count(),
            SpatialOptimizationPriority::QueryQuality,
        );
        let index = AdaptiveBoundsIndex::build(
            profile,
            mesh2.triangle_bounds(),
            AdaptiveBoundsOptions::default(),
        )?;
        let mut interfering_pairs = Vec::new();
        for first in 0..mesh1.triangle_count() {
            let triangle1 = mesh1.triangle(first);
            let bounds = rcmg_geometry::AABB::from_points(&triangle1);
            for second in index.query_aabb(&bounds)? {
                let triangle2 = mesh2.triangle(*second);
                if triangle_triangle_intersect(
                    triangle1[0],
                    triangle1[1],
                    triangle1[2],
                    triangle2[0],
                    triangle2[1],
                    triangle2[2],
                )
                .intersects()
                {
                    interfering_pairs.push((first, *second));
                }
            }
        }

        Ok(InterferenceResult {
            has_interference: !interfering_pairs.is_empty(),
            interfering_pairs,
            // 三角形表面相交不能可靠推出闭合实体体积或穿透深度。
            interference_volume: 0.0,
            max_penetration: 0.0,
        })
    }
}
