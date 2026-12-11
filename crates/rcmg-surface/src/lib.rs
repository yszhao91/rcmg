//! 参数曲面、解析微分与有限求交。
//!
//! 提供 NURBS、解析参数曲面、挤出/旋转/放样、三角 Bezier 和裁剪；
//! `nurbs_differential` 与 `analysis` 复用解析 jet，报告主曲率及方向资格。
//! `boundary_surface` / `continuity` 构造并验证边界约束；`intersection`
//! 提供局部精化、分支追踪和有限发现，保留未决与终止边界。
//! 采样偏移不等于精确等距曲面；本库没有通用 SDF/等值面模块，
//! 网格细分属于 rcmg-mesh，不能据参数曲面类型推断任意求交完备性。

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
    SampleDisplacementError, SurfaceOperations, displace_sample_rows, intersect_surfaces,
    offset_surface, project_point_to_surface,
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
