//! 曲面数学
//!
//! 提供参数曲面与隐式曲面：
//! - NURBS 曲面
//! - Coons 曲面
//! - 隐式曲面（SDF、等值面）
//! - 曲面操作（求值、法线、曲率、UV 映射）

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

pub mod analysis;
pub mod boundary_surface;
pub mod cone;
pub mod continuity;
pub mod cylinder;
pub mod extrusion;
pub mod intersection;
pub mod loft;
pub mod nurbs;
pub mod nurbs_differential;
pub mod operations;
pub mod plane;
pub mod revolution;
pub mod ruled;
pub mod sphere;
pub mod torus;
pub mod triangular_bezier;
pub mod trimmed;

pub use analysis::{
    ParameterizationMethod, PrincipalDirectionStatus, SurfaceAnalysis, SurfaceAnalysisError,
    SurfaceCurvature, SurfaceQuality, SurfaceType, evaluate_surface_quality, parameterize_points,
};
pub use boundary_surface::{
    BoundarySurfaceBuild, BoundarySurfaceConstraint, BoundarySurfaceDefinition,
    BoundarySurfaceError, BoundarySurfaceOptions, build_boundary_surface,
};
pub use cone::ConicalSurface;
pub use continuity::{
    SurfaceBoundaryDifferential, SurfaceBoundaryTrace, SurfaceContinuityError,
    SurfaceContinuityLevel, SurfaceContinuityOptions, SurfaceContinuityReport,
    SurfaceContinuitySample, analyze_surface_continuity,
};
pub use cylinder::CylindricalSurface;
pub use extrusion::ExtrusionSurface;
pub use intersection::{
    CurveSurfaceIntersection, Surface, SurfaceSurfaceIntersection, curve_surface_intersection,
    ray_surface_intersection, surface_surface_intersection,
};
pub use loft::LoftSurface;
pub use nurbs::NurbsSurface;
pub use nurbs_differential::{
    NurbsSurfaceDifferentialError, NurbsSurfaceJet, evaluate_nurbs_surface_jet,
};
pub use operations::{
    SurfaceOperations, intersect_surfaces, offset_surface, project_point_to_surface,
};
pub use plane::PlaneSurface;
pub use revolution::SurfaceOfRevolution;
pub use ruled::RuledSurface;
pub use sphere::SphericalSurface;
pub use torus::ToroidalSurface;
pub use triangular_bezier::{
    RationalTriangularBezierSurface, TriangularBezierBoundary, TriangularBezierBoundaryControlNet,
    TriangularBezierBoundaryJet, TriangularBezierError, TriangularBezierFlatness,
    TriangularBezierJacobianCertificate, TriangularBezierSubtriangle, TriangularBezierSurfaceJet,
    TriangularSurfaceProjection, TriangularSurfaceProjectionOptions,
};
pub use trimmed::{TrimCurve, TrimError, TrimLoop, TrimmedSurface};
