//! 解析支撑面与原始 B-Rep 修剪参数语义的强类型桥接。

#[cfg(test)]
mod tests;

mod continuity;

use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

use crate::{ExactAnalyticSurface, ExactSurfaceParameterError};

/// 一张解析 B-Rep 面的原始参数化；支撑求交与修剪参数域不得混为一谈。
#[derive(Debug, Clone, Copy)]
pub(crate) struct FaceParameterization<'a> {
    geometry: Option<&'a SurfaceGeometry>,
    analytic: Option<ExactAnalyticSurface>,
}

impl<'a> FaceParameterization<'a> {
    pub(crate) const fn analytic(analytic: ExactAnalyticSurface) -> Self {
        Self {
            geometry: None,
            analytic: Some(analytic),
        }
    }

    pub(crate) fn from_geometry(geometry: &'a SurfaceGeometry) -> Option<Self> {
        let analytic = ExactAnalyticSurface::from_geometry(geometry);
        if analytic.is_none() && !matches!(geometry, SurfaceGeometry::CurveExtrusion { .. }) {
            return None;
        }
        Some(Self {
            geometry: Some(geometry),
            analytic,
        })
    }

    pub(crate) const fn analytic_support(self) -> Option<ExactAnalyticSurface> {
        self.analytic
    }

    /// 当前面的原始 p-curve 是否与解析支撑面的参数坐标一致。
    pub(crate) const fn uses_analytic_parameter_coordinates(self) -> bool {
        !matches!(self.geometry, Some(SurfaceGeometry::CurveExtrusion { .. }))
    }

    /// 是否为原始参数均为仿射坐标的直线拉伸面。
    pub(crate) const fn is_line_curve_extrusion(self) -> bool {
        matches!(
            self.geometry,
            Some(SurfaceGeometry::CurveExtrusion {
                profile: CurveGeometry::Line { .. },
                ..
            })
        )
    }

    /// 返回原始拉伸面的生成方向；仅暴露 p-curve 解析投影所需的最小语义。
    pub(crate) const fn curve_extrusion_direction(self) -> Option<XYZ<f32>> {
        match self.geometry {
            Some(SurfaceGeometry::CurveExtrusion { direction, .. }) => Some(*direction),
            _ => None,
        }
    }

    /// 返回曲线挤出面的权威轮廓；只用于构造保持原生参数语义的解析 p-curve。
    pub(crate) const fn curve_extrusion_profile(self) -> Option<&'a CurveGeometry> {
        match self.geometry {
            Some(SurfaceGeometry::CurveExtrusion { profile, .. }) => Some(profile),
            _ => None,
        }
    }

    /// 返回不携带几何载荷的稳定诊断类型，避免错误路径打印整张 NURBS 曲面。
    pub(crate) const fn diagnostic_kind(self) -> &'static str {
        match self.geometry {
            Some(SurfaceGeometry::CurveExtrusion { profile, .. }) => match profile {
                CurveGeometry::Line { .. } => "curve-extrusion-line",
                CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. } => {
                    "curve-extrusion-circle"
                }
                CurveGeometry::Nurbs(_) => "curve-extrusion-nurbs",
                CurveGeometry::SweepRail { .. } => "curve-extrusion-sweep-rail",
                CurveGeometry::LoftRail { .. } => "curve-extrusion-loft-rail",
            },
            Some(SurfaceGeometry::Plane(_)) => "plane",
            Some(SurfaceGeometry::Cylinder(_)) => "cylinder",
            Some(SurfaceGeometry::Cone(_)) => "cone",
            Some(SurfaceGeometry::Sphere(_)) => "sphere",
            Some(SurfaceGeometry::Torus(_)) => "torus",
            Some(_) => "brep-surface",
            None => "analytic-surface",
        }
    }

    pub(crate) fn project(
        self,
        point: XYZ<f32>,
        tolerance: f32,
    ) -> Result<[f32; 2], ExactSurfaceParameterError> {
        match self.geometry {
            Some(geometry) => ExactAnalyticSurface::project_geometry(geometry, point, tolerance)
                .map(|value| value.0),
            None => self
                .analytic
                .ok_or(ExactSurfaceParameterError::UnsupportedSurface)?
                .project(point, tolerance),
        }
    }

    /// 测量用解析投影保留f64中间值及原native UV；一般母线仍由原投影Owner处理。
    pub(crate) fn project_for_measurement(
        self,
        point: XYZ<f64>,
        tolerance: f32,
    ) -> Result<[f64; 2], ExactSurfaceParameterError> {
        use crate::exact_surface_parameter::{
            circular_extrusion_profile, project_circular_extrusion, widen,
        };
        if let Some(SurfaceGeometry::CurveExtrusion { profile, direction }) = self.geometry {
            if let Some((center, normal, reference, _, _, _)) = circular_extrusion_profile(profile)
            {
                return project_circular_extrusion(
                    widen(center),
                    widen(normal),
                    widen(reference),
                    widen(*direction),
                    point,
                    f64::from(tolerance),
                )
                .map(|value| value.0);
            }
            if !matches!(profile, CurveGeometry::Line { .. }) {
                return self
                    .project(
                        XYZ::new(point.x as f32, point.y as f32, point.z as f32),
                        tolerance,
                    )
                    .map(|uv| uv.map(f64::from));
            }
        }
        self.analytic
            .ok_or(ExactSurfaceParameterError::UnsupportedSurface)?
            .to_f64()
            .project(point, f64::from(tolerance))
    }

    pub(crate) fn evaluate(self, uv: [f32; 2]) -> XYZ<f32> {
        match self.geometry {
            Some(SurfaceGeometry::CurveExtrusion { profile, direction }) => {
                rcmg_topo::evaluate_curve(profile, uv[0]) + *direction * uv[1]
            }
            _ => self
                .analytic
                .expect("无原始几何的参数化必须持有解析支撑面")
                .evaluate(uv),
        }
    }

    pub(crate) const fn u_period(self) -> f32 {
        match self.geometry {
            Some(SurfaceGeometry::CurveExtrusion {
                profile: CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. },
                ..
            }) => core::f32::consts::TAU,
            _ => match self.analytic {
                Some(surface) => surface.u_period(),
                None => 0.0,
            },
        }
    }

    /// 将参数域分类容差限制到调用方给出的三维几何预算内。
    ///
    /// `CurveExtrusion` 的 U/V 坐标不是等距坐标：圆弧 U 的空间速度为半径，
    /// V 的空间速度为拉伸向量长度。若直接使用参数容差，会在大半径面上制造
    /// 比几何预算更宽的伪边界带。
    pub(crate) fn domain_parameter_tolerance(
        self,
        requested: f32,
        geometric_tolerance: f32,
    ) -> f32 {
        let Some(SurfaceGeometry::CurveExtrusion { profile, direction }) = self.geometry else {
            return requested;
        };
        let profile_scale = match profile {
            CurveGeometry::Line { start, end } => (*end - *start).length(),
            CurveGeometry::Arc { radius, .. } | CurveGeometry::CircularArc { radius, .. } => {
                radius.abs()
            }
            CurveGeometry::Nurbs(_)
            | CurveGeometry::SweepRail { .. }
            | CurveGeometry::LoftRail { .. } => 1.0,
        };
        let metric_scale = profile_scale.max(direction.length()).max(1.0);
        requested.min(geometric_tolerance / metric_scale)
    }
}
