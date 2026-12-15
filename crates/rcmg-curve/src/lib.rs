#![no_std]

//! # rcmg-curve
//!
//! 曲线数学模块，提供参数曲线的定义、求值与操作。
//!
//! ## 功能模块
//!
//! - `bezier`: 贝塞尔曲线（2 次、3 次）
//! - `bspline`: B 样条曲线
//! - `nurbs`: NURBS 曲线（非均匀有理 B 样条）
//! - `arc`: 圆弧和椭圆弧
//! - `operations`: 曲线操作（偏移、求交、投影、长度计算）
//!
//! ## 示例
//!
//! ```
//! use rcmg_curve::bezier::QuadraticBezier;
//! use rcmg_core::XYZ;
//!
//! let curve = QuadraticBezier::new(
//!     XYZ::new(0.0, 0.0, 0.0),
//!     XYZ::new(1.0, 2.0, 0.0),
//!     XYZ::new(2.0, 0.0, 0.0),
//! );
//!
//! let point = curve.evaluate(0.5);
//! ```

extern crate alloc;
#[cfg(any(test, feature = "std"))]
extern crate std;

pub mod arc;
pub mod bezier;
pub mod bspline;
pub mod control;
pub mod fillet;
pub mod fitting;
pub mod frame;
pub mod interpolation;
pub mod intersection;
pub mod involute;
pub mod jet;
pub mod segment;
pub use segment::{CurveKind, CurveSegment};
pub mod nurbs;
pub mod offset;
pub mod operations;
pub mod parametric;
pub use parametric::{
    ArcProjection, ArcProjectionError, ArcProjectionLocation, ClosedCurveSegment,
    CubicOffsetOptions, CurveEditError, CurveOffsetApproximation, ParametricCurve,
};
pub mod polyline;
pub mod profile;

mod scalar;
pub mod spline_basis;

pub use arc::{CircleArc, EllipseArc};
pub use bezier::{CubicBezier, QuadraticBezier};
pub use bspline::BSpline;
pub use control::CurveControl;
pub use fillet::fillet_polyline;
pub use fitting::{
    FitError, FitResult, fit_approximation, fit_bezier_least_squares, fit_interpolation,
};
pub use frame::{PolylineFrame, PolylineFrameError, rotation_minimizing_frames};
pub use intersection::{
    CurveIntersectionError, CurveIntersectionOptions, CurveIntersectionReport, IntersectionPoint,
    IntersectionType, UnresolvedCurveRegion, UnresolvedReason, curve_curve_intersection,
    curve_curve_intersection_with_options, curve_plane_intersection,
    curve_plane_intersection_with_options, curve_self_intersection,
};
pub use involute::{Involute, InvoluteError};
pub use jet::CurveJet;
pub use nurbs::{FrozenNurbsView, NurbsCurve, NurbsLayoutError, NurbsProjectionError};
pub use offset::{
    OffsetCurve, OffsetDirection, OffsetError, OffsetOptions, OffsetSampling, sample_offset_curve,
};
pub use operations::{
    Curve, adaptive_subdivide, curve_length, fixed_curve_length_with, intersect_curves,
    project_point_to_curve, sample_curve,
};
pub use polyline::{
    PolylinePath, PolylinePathError, PolylinePathLimits, PolylineSample, PolylineVertexSide,
};
pub use profile::{
    ClosedSectionError, ClosedSectionOptions, align_closed_section, correspond_closed_sections,
    resample_closed_section,
};

pub use offset::displace_polyline_turns;
