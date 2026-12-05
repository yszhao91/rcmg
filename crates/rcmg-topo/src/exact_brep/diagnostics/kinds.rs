//! 原几何表示类别；只读现有规范枚举，不复制几何数据。
use super::*;
use crate::SurfaceGeometry;

/// 返回原生曲面表示类别，不推断它的几何等价。
pub fn surface_kind(surface: &SurfaceGeometry) -> ExactSurfaceKind {
    match surface {
        SurfaceGeometry::Offset { .. } => ExactSurfaceKind::Offset,
        SurfaceGeometry::Nurbs(_) => ExactSurfaceKind::Nurbs,
        SurfaceGeometry::RationalTriangularBezier(_) => ExactSurfaceKind::RationalTriangularBezier,
        SurfaceGeometry::Plane(_) => ExactSurfaceKind::Plane,
        SurfaceGeometry::Cylinder(_) => ExactSurfaceKind::Cylinder,
        SurfaceGeometry::Sphere(_) => ExactSurfaceKind::Sphere,
        SurfaceGeometry::Cone(_) => ExactSurfaceKind::Cone,
        SurfaceGeometry::Torus(_) => ExactSurfaceKind::Torus,
        SurfaceGeometry::Revolution(_) => ExactSurfaceKind::Revolution,
        SurfaceGeometry::Loft(_) => ExactSurfaceKind::Loft,
        SurfaceGeometry::Extrusion(_) => ExactSurfaceKind::Extrusion,
        SurfaceGeometry::Ruled(_) => ExactSurfaceKind::Ruled,
        SurfaceGeometry::CurveExtrusion { .. } => ExactSurfaceKind::CurveExtrusion,
        SurfaceGeometry::CurveRevolution { .. } => ExactSurfaceKind::CurveRevolution,
        SurfaceGeometry::CurveSweep { .. } => ExactSurfaceKind::CurveSweep,
        SurfaceGeometry::CurveLoft { .. } => ExactSurfaceKind::CurveLoft,
    }
}

/// 返回原生曲线表示类别，保留精度/来源与原生参数身份。
pub fn curve_kind(curve: &crate::CurveGeometry) -> ExactCurveKind {
    match curve {
        crate::CurveGeometry::Nurbs(_) => ExactCurveKind::Nurbs,
        crate::CurveGeometry::Line { .. } => ExactCurveKind::Line,
        crate::CurveGeometry::Arc { .. } => ExactCurveKind::Arc,
        crate::CurveGeometry::CircularArc { .. } => ExactCurveKind::CircularArc,
        crate::CurveGeometry::SweepRail { .. } => ExactCurveKind::SweepRail,
        crate::CurveGeometry::LoftRail { .. } => ExactCurveKind::LoftRail,
    }
}
