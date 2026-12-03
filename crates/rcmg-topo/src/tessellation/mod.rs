//! 精确 B-Rep 到误差受控三角网格的派生缓存生成。

mod analytic;
mod contours;
mod curve;
mod curve_bounds;
mod dispatcher;
mod edge_api;
mod loft;
mod nurbs;
mod offset;
mod plane;
mod polygon;
mod quality;
mod revolution;
mod sweep;
mod triangular;
mod types;
mod work;

pub use contours::{
    TessellatedBRepContours, TessellatedBoundarySpan, TessellatedTriangleBoundary,
    tessellate_brep_with_contour_masks, tessellate_brep_with_contours,
    tessellate_brep_with_contours_and_boundary,
};
pub use curve::{circular_arc_axes, try_circular_arc_axes};
pub use curve_bounds::analytic_curve_bounds;
pub use dispatcher::{
    tessellate_brep, tessellate_brep_with_boundary, tessellate_brep_with_work,
    tessellate_brep_with_work_and_boundary, tessellate_face, tessellate_face_with_work,
};
pub use edge_api::{tessellate_curve, tessellate_edge, tessellate_edge_with_boundary};
pub use plane::sample_loop as tessellate_loop_with_work_and_boundary;
pub use types::{
    TessellatedBRep, TessellatedTriangleEdgeSource, TessellationError, TessellationOptions,
    TessellationUvPoint,
};
pub use work::TessellationWorkError;

use rcmg_core::XYZ;

use crate::SurfaceGeometry;

/// 在曲线原生参数处求值，供精确特征构造器复用统一几何语义。
pub fn evaluate_curve(curve: &crate::CurveGeometry, parameter: f32) -> XYZ<f32> {
    curve::evaluate(curve, parameter)
}

/// 在归一化参数处求值程序化放样曲面及其单位法向。
pub fn evaluate_loft_surface(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
) -> Result<(XYZ<f32>, XYZ<f32>), TessellationError> {
    let SurfaceGeometry::CurveLoft {
        sections,
        section_parameter_ranges,
        section_parameters,
        closed,
        ruled,
        start_condition,
        end_condition,
    } = surface
    else {
        return Err(TessellationError::UnsupportedSurface(
            "目标不是程序化放样曲面",
        ));
    };
    let context = loft::LoftEvaluationContext::new(
        sections,
        section_parameter_ranges,
        section_parameters,
        *closed,
        *ruled,
        *start_condition,
        *end_condition,
    );
    loft::evaluate_surface_geometry(&context, uv)
}

/// 求值扫掠规律的旋转最小化截面标架。
pub fn evaluate_sweep_frame(law: &crate::SweepLaw, parameter: f32) -> crate::SweepFrame {
    sweep::frame_at(law, parameter)
}

/// 将截面局部点放置到扫掠路径参数处。
pub fn evaluate_sweep_point(
    law: &crate::SweepLaw,
    profile_offset: XYZ<f32>,
    parameter: f32,
) -> XYZ<f32> {
    sweep::evaluate_rail(law, profile_offset, parameter)
}

#[cfg(test)]
mod precision_contract_tests;

#[cfg(test)]
mod linear_boundary_tests;
