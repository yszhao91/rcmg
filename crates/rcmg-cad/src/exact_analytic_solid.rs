//! 常用闭合解析实体的点成员关系与面片邻域分类。

use core::fmt;
use rcmg_core::XYZ;
use rcmg_surface::{ConicalSurface, CylindricalSurface, SphericalSurface, ToroidalSurface};

use crate::OtherSolidNeighborhood;

/// 可闭式分类的解析实体。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExactAnalyticSolid {
    /// 实心球。
    Sphere(SphericalSurface<f32>),
    /// 沿轴向距离截断的实心圆柱。
    FiniteCylinder {
        /// 无限圆柱支撑面。
        surface: CylindricalSurface<f32>,
        /// 最小轴向距离。
        minimum: f32,
        /// 最大轴向距离。
        maximum: f32,
    },
    /// 位于圆锥正轴半空间中的实心锥台。
    ConeFrustum {
        /// 无限圆锥支撑面。
        surface: ConicalSurface<f32>,
        /// 从顶点开始的最小轴向高度。
        minimum_height: f32,
        /// 从顶点开始的最大轴向高度。
        maximum_height: f32,
    },
    /// 主半径大于次半径的常规实心环体。
    Torus(ToroidalSurface<f32>),
}

impl ExactAnalyticSolid {
    /// 验证实体参数。
    pub fn validate(&self) -> Result<(), AnalyticSolidError> {
        match self {
            Self::Sphere(surface) => validate_radius(surface.radius),
            Self::FiniteCylinder {
                surface,
                minimum,
                maximum,
            } => {
                validate_axis(surface.axis)?;
                validate_radius(surface.radius)?;
                validate_interval(*minimum, *maximum)
            }
            Self::ConeFrustum {
                surface,
                minimum_height,
                maximum_height,
            } => {
                validate_axis(surface.axis)?;
                if !surface.half_angle.is_finite()
                    || surface.half_angle <= 0.0
                    || surface.half_angle >= core::f32::consts::FRAC_PI_2
                {
                    return Err(AnalyticSolidError::InvalidAngle);
                }
                if *minimum_height < 0.0 {
                    return Err(AnalyticSolidError::InvalidInterval);
                }
                validate_interval(*minimum_height, *maximum_height)
            }
            Self::Torus(surface) => {
                validate_axis(surface.axis)?;
                validate_radius(surface.major_radius)?;
                validate_radius(surface.minor_radius)?;
                if surface.major_radius <= surface.minor_radius {
                    return Err(AnalyticSolidError::SelfIntersectingTorus);
                }
                Ok(())
            }
        }
    }

    /// 返回负内、零边界、正外的解析隐式值。
    pub fn signed_value(&self, point: XYZ<f32>) -> Result<f32, AnalyticSolidError> {
        self.validate()?;
        if !finite(point) {
            return Err(AnalyticSolidError::NonFinitePoint);
        }
        Ok(match self {
            Self::Sphere(surface) => (point - surface.center).length() - surface.radius,
            Self::FiniteCylinder {
                surface,
                minimum,
                maximum,
            } => {
                let axis = surface.axis.normalize();
                let delta = point - surface.origin;
                let axial = delta.dot(axis);
                let radial = (delta - axis * axial).length();
                (radial - surface.radius)
                    .max(*minimum - axial)
                    .max(axial - *maximum)
            }
            Self::ConeFrustum {
                surface,
                minimum_height,
                maximum_height,
            } => {
                let axis = surface.axis.normalize();
                let delta = point - surface.apex;
                let axial = delta.dot(axis);
                let radial = (delta - axis * axial).length();
                (radial - axial * surface.half_angle.tan())
                    .max(*minimum_height - axial)
                    .max(axial - *maximum_height)
            }
            Self::Torus(surface) => {
                let axis = surface.axis.normalize();
                let delta = point - surface.center;
                let axial = delta.dot(axis);
                let radial = (delta - axis * axial).length();
                ((radial - surface.major_radius).powi(2) + axial * axial).sqrt()
                    - surface.minor_radius
            }
        })
    }

    /// 按容差分类点成员关系。
    pub fn classify(
        &self,
        point: XYZ<f32>,
        tolerance: f32,
    ) -> Result<AnalyticPointLocation, AnalyticSolidError> {
        validate_tolerance(tolerance)?;
        let value = self.signed_value(point)?;
        Ok(if value > tolerance {
            AnalyticPointLocation::Outside
        } else if value < -tolerance {
            AnalyticPointLocation::Inside
        } else {
            AnalyticPointLocation::Boundary
        })
    }

    /// 分类面片法向两侧探针，供统一布尔面片选择规则使用。
    pub fn classify_neighborhood(
        &self,
        point: XYZ<f32>,
        normal: XYZ<f32>,
        probe_distance: f32,
        tolerance: f32,
    ) -> Result<OtherSolidNeighborhood, AnalyticSolidError> {
        validate_tolerance(tolerance)?;
        if !probe_distance.is_finite() || probe_distance <= tolerance {
            return Err(AnalyticSolidError::InvalidProbe);
        }
        let normal_length = normal.length();
        if !normal_length.is_finite() || normal_length <= tolerance {
            return Err(AnalyticSolidError::InvalidProbe);
        }
        let direction = normal / normal_length;
        let negative = self.classify(point - direction * probe_distance, tolerance)?;
        let positive = self.classify(point + direction * probe_distance, tolerance)?;
        if negative == AnalyticPointLocation::Boundary
            || positive == AnalyticPointLocation::Boundary
        {
            return Err(AnalyticSolidError::AmbiguousProbe);
        }
        Ok(OtherSolidNeighborhood {
            negative_inside: negative == AnalyticPointLocation::Inside,
            positive_inside: positive == AnalyticPointLocation::Inside,
        })
    }
}

/// 点相对于解析实体的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalyticPointLocation {
    /// 实体内部。
    Inside,
    /// 实体外部。
    Outside,
    /// 边界容差带内。
    Boundary,
}

/// 解析实体分类错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalyticSolidError {
    /// 半径不是有限正数。
    InvalidRadius,
    /// 轴方向退化。
    InvalidAxis,
    /// 截断范围非法。
    InvalidInterval,
    /// 圆锥半角非法。
    InvalidAngle,
    /// 环面自相交或退化。
    SelfIntersectingTorus,
    /// 点包含非有限坐标。
    NonFinitePoint,
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 探针距离或法向非法。
    InvalidProbe,
    /// 探针仍位于边界容差带。
    AmbiguousProbe,
}

impl fmt::Display for AnalyticSolidError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidRadius => "解析实体半径必须是有限正数",
            Self::InvalidAxis => "解析实体轴方向退化",
            Self::InvalidInterval => "解析实体截断范围非法",
            Self::InvalidAngle => "解析圆锥半角非法",
            Self::SelfIntersectingTorus => "当前解析分类器不接受自相交环面",
            Self::NonFinitePoint => "解析实体分类点包含非有限坐标",
            Self::InvalidTolerance => "解析实体分类容差必须是有限正数",
            Self::InvalidProbe => "解析实体邻域探针距离或法向非法",
            Self::AmbiguousProbe => "解析实体邻域探针仍位于边界容差带",
        };
        formatter.write_str(message)
    }
}

fn validate_radius(radius: f32) -> Result<(), AnalyticSolidError> {
    if radius.is_finite() && radius > 0.0 {
        Ok(())
    } else {
        Err(AnalyticSolidError::InvalidRadius)
    }
}

fn validate_axis(axis: XYZ<f32>) -> Result<(), AnalyticSolidError> {
    if finite(axis) && axis.length() > 1.0e-8 {
        Ok(())
    } else {
        Err(AnalyticSolidError::InvalidAxis)
    }
}

fn validate_interval(minimum: f32, maximum: f32) -> Result<(), AnalyticSolidError> {
    if minimum.is_finite() && maximum.is_finite() && minimum < maximum {
        Ok(())
    } else {
        Err(AnalyticSolidError::InvalidInterval)
    }
}

fn validate_tolerance(tolerance: f32) -> Result<(), AnalyticSolidError> {
    if tolerance.is_finite() && tolerance > 0.0 {
        Ok(())
    } else {
        Err(AnalyticSolidError::InvalidTolerance)
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
