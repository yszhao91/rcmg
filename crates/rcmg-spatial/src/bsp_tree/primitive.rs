//! 原f32三角形通过公共Geometry法向接入f64 BSP；非退化与数值失败严格区分。
use super::{BspPlane, PointClassification};
use crate::{PlaneBspBuildError, PlanePartitionPrimitive, PlaneRelation, PlaneSplit};
use rcmg_core::XYZ;
use rcmg_geometry::{Plane, TriangleNormalError, triangle_unit_normal_f32};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle {
    pub vertices: [XYZ<f32>; 3],
}

impl Triangle {
    pub const fn new(v0: XYZ<f32>, v1: XYZ<f32>, v2: XYZ<f32>) -> Self {
        Self {
            vertices: [v0, v1, v2],
        }
    }

    /// 仅严格共线返回None；非有限或数值表示问题返回Err。
    pub fn plane(&self) -> Result<Option<BspPlane>, PlaneBspBuildError> {
        let Some(normal) =
            triangle_unit_normal_f32(self.vertices).map_err(|error| match error {
                TriangleNormalError::NonFiniteInput => PlaneBspBuildError::InvalidPrimitive,
                TriangleNormalError::NumericalRange => PlaneBspBuildError::NumericalFailure,
            })?
        else {
            return Ok(None);
        };
        let point = self.vertices[0];
        let origin = XYZ::new(f64::from(point.x), f64::from(point.y), f64::from(point.z));
        Ok(Some(BspPlane::from_geometry_plane(Plane {
            origin,
            normal,
        })?))
    }

    pub fn classify(
        &self,
        plane: &BspPlane,
        tolerance: f64,
    ) -> Result<TriangleClassification, PlaneBspBuildError> {
        let mut front = false;
        let mut back = false;
        for vertex in self.vertices {
            match plane.classify_point(vertex, tolerance)? {
                PointClassification::Front => front = true,
                PointClassification::Back => back = true,
                PointClassification::Coplanar => {}
            }
        }
        Ok(match (front, back) {
            (true, true) => TriangleClassification::Spanning,
            (true, false) => TriangleClassification::Front,
            (false, true) => TriangleClassification::Back,
            (false, false) => TriangleClassification::Coplanar,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriangleClassification {
    Front,
    Back,
    Coplanar,
    Spanning,
}

impl PlanePartitionPrimitive<f64> for Triangle {
    fn partition_plane(&self) -> Result<Plane<f64>, PlaneBspBuildError> {
        self.plane()?
            .map(BspPlane::as_geometry_plane)
            .ok_or(PlaneBspBuildError::InvalidPrimitive)
    }

    fn classify_against(
        &self,
        plane: &Plane<f64>,
        tolerance: f64,
    ) -> Result<PlaneRelation, PlaneBspBuildError> {
        Ok(
            match self.classify(&BspPlane::from_geometry_plane(*plane)?, tolerance)? {
                TriangleClassification::Front => PlaneRelation::Front,
                TriangleClassification::Back => PlaneRelation::Back,
                TriangleClassification::Coplanar => PlaneRelation::Coplanar,
                TriangleClassification::Spanning => PlaneRelation::Spanning,
            },
        )
    }

    fn split_by_plane(
        &self,
        plane: &Plane<f64>,
        tolerance: f64,
    ) -> Result<PlaneSplit<Self>, PlaneBspBuildError> {
        let result =
            crate::split_triangle(self, &BspPlane::from_geometry_plane(*plane)?, tolerance)?;
        Ok(PlaneSplit::new(result.front, result.back))
    }
}
