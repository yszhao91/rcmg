//! 派生平面保留一个原支撑点；不把大世界offset窄化为f32或反推新的平面。
use crate::PlaneBspBuildError;
use rcmg_core::{XYZ, reduction::norm};
use rcmg_geometry::Plane;

/// `normal·(point-origin)=0`；唯一权威表示沿用Geometry `Plane<f64>`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BspPlane {
    plane: Plane<f64>,
}

impl BspPlane {
    /// 从`normal·point-distance=0`构造；非法或无法表示的系数明确失败。
    pub fn new(normal: XYZ<f64>, distance: f64) -> Result<Self, PlaneBspBuildError> {
        if ![normal.x, normal.y, normal.z, distance]
            .into_iter()
            .all(f64::is_finite)
            || normal == XYZ::ZERO
        {
            return Err(PlaneBspBuildError::InvalidPrimitive);
        }
        let length = norm([normal.x, normal.y, normal.z].into_iter());
        if !length.is_finite() || length <= 0. {
            return Err(PlaneBspBuildError::NumericalFailure);
        }
        let unit = normal / length;
        let offset = distance / length;
        if !offset.is_finite()
            || (distance != 0. && offset == 0.)
            || [unit.x, unit.y, unit.z]
                .into_iter()
                .zip([normal.x, normal.y, normal.z])
                .any(|(unit, raw)| raw != 0. && unit == 0.)
        {
            return Err(PlaneBspBuildError::NumericalFailure);
        }
        let result = Self::from_geometry_plane(Plane {
            origin: unit * offset,
            normal: unit,
        })?;
        if offset != 0. && result.distance() == 0. {
            return Err(PlaneBspBuildError::NumericalFailure);
        }
        Ok(result)
    }

    /// 单位法向，无量纲；调用者不可修改派生状态破坏支撑点合同。
    pub fn normal(&self) -> XYZ<f64> {
        self.plane.normal
    }

    /// 派生方程offset，单位为模型长度；不另保存与支撑点并行的第二权威字段。
    pub fn distance(&self) -> f64 {
        self.plane.normal.dot(self.plane.origin)
    }

    /// 有符号模型距离，先扩宽源点并在原支撑点处相减，再计算点积。
    pub fn distance_to_point(&self, point: XYZ<f32>) -> Result<f64, PlaneBspBuildError> {
        if ![point.x, point.y, point.z].into_iter().all(f32::is_finite) {
            return Err(PlaneBspBuildError::InvalidPrimitive);
        }
        let point = XYZ::new(f64::from(point.x), f64::from(point.y), f64::from(point.z));
        let distance = self.plane.distance_to_point(point);
        if distance.is_finite() {
            Ok(distance)
        } else {
            Err(PlaneBspBuildError::NumericalFailure)
        }
    }

    pub fn classify_point(
        &self,
        point: XYZ<f32>,
        tolerance: f64,
    ) -> Result<PointClassification, PlaneBspBuildError> {
        if !tolerance.is_finite() || tolerance < 0. {
            return Err(PlaneBspBuildError::InvalidOptions);
        }
        let distance = self.distance_to_point(point)?;
        Ok(if distance > tolerance {
            PointClassification::Front
        } else if distance < -tolerance {
            PointClassification::Back
        } else {
            PointClassification::Coplanar
        })
    }

    pub(super) fn as_geometry_plane(self) -> Plane<f64> {
        self.plane
    }

    pub(super) fn from_geometry_plane(plane: Plane<f64>) -> Result<Self, PlaneBspBuildError> {
        let n = plane.normal;
        if ![
            plane.origin.x,
            plane.origin.y,
            plane.origin.z,
            n.x,
            n.y,
            n.z,
        ]
        .into_iter()
        .all(f64::is_finite)
        {
            return Err(PlaneBspBuildError::InvalidPrimitive);
        }
        let length = norm([n.x, n.y, n.z].into_iter());
        if !length.is_finite() || length <= 0. {
            return Err(PlaneBspBuildError::InvalidPrimitive);
        }
        let normal = n / length;
        if [normal.x, normal.y, normal.z]
            .into_iter()
            .zip([n.x, n.y, n.z])
            .any(|(unit, raw)| raw != 0. && unit == 0.)
        {
            return Err(PlaneBspBuildError::NumericalFailure);
        }
        let result = Self {
            plane: Plane { normal, ..plane },
        };
        if !result.distance().is_finite() {
            return Err(PlaneBspBuildError::NumericalFailure);
        }
        Ok(result)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointClassification {
    Front,
    Back,
    Coplanar,
}
