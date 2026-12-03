//! 已认证拓扑端点的pcurve锚定；原端点预算、反投影与错误顺序保持。
use super::{projected_pcurve_parameterized, projection_diagnostic};
use crate::{
    IntersectionMaterializeError, IntersectionMaterializeOptions,
    exact_intersection_materialize::IntersectionProjectionStage,
    exact_intersection_trim::FaceParameterization,
    exact_numeric_tolerance::{
        accumulated_tolerance_budget, certified_surface_projection_tolerance,
    },
    exact_parameter_geometry::unwrap_periodic_near,
};
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, ParametricCurve2D};

/// 已认证的三维端点及其可选权威曲面参数。
#[derive(Debug, Clone, Copy)]
pub(crate) struct ProjectionEndpointAnchor {
    pub(crate) point: XYZ<f32>,
    pub(crate) surface_parameter: Option<[f32; 2]>,
}

pub(crate) fn projected_pcurve_with_endpoints_parameterized(
    curve: &CurveGeometry,
    range: (f32, f32),
    surface: FaceParameterization<'_>,
    start_anchor: ProjectionEndpointAnchor,
    end_anchor: ProjectionEndpointAnchor,
    endpoint_tolerance: f32,
    options: IntersectionMaterializeOptions,
) -> Result<ParametricCurve2D, IntersectionMaterializeError> {
    if !endpoint_tolerance.is_finite() || endpoint_tolerance <= 0.0 {
        return Err(projection_diagnostic(
            IntersectionProjectionStage::InvalidEndpointTolerance,
            None,
            None,
            None,
            endpoint_tolerance,
        ));
    }
    let curve_start = rcmg_topo::evaluate_curve(curve, range.0);
    let curve_end = rcmg_topo::evaluate_curve(curve, range.1);
    let start_residual = (curve_start - start_anchor.point).length();
    let start_budget =
        accumulated_tolerance_budget(0.0, endpoint_tolerance, curve_start, start_anchor.point)
            .ok_or_else(|| {
                projection_diagnostic(
                    IntersectionProjectionStage::InvalidEndpointTolerance,
                    Some(range.0),
                    Some(curve_start),
                    Some(start_residual),
                    endpoint_tolerance,
                )
            })?;
    if start_residual > start_budget {
        return Err(projection_diagnostic(
            IntersectionProjectionStage::StartEndpointAnchor,
            Some(range.0),
            Some(curve_start),
            Some(start_residual),
            start_budget,
        ));
    }
    let end_residual = (curve_end - end_anchor.point).length();
    let end_budget =
        accumulated_tolerance_budget(0.0, endpoint_tolerance, curve_end, end_anchor.point)
            .ok_or_else(|| {
                projection_diagnostic(
                    IntersectionProjectionStage::InvalidEndpointTolerance,
                    Some(range.1),
                    Some(curve_end),
                    Some(end_residual),
                    endpoint_tolerance,
                )
            })?;
    if end_residual > end_budget {
        return Err(projection_diagnostic(
            IntersectionProjectionStage::EndEndpointAnchor,
            Some(range.1),
            Some(curve_end),
            Some(end_residual),
            end_budget,
        ));
    }
    let pcurve = projected_pcurve_parameterized(curve, range, surface, options)?;
    let raw_start = pcurve.evaluate(range.0).map_err(|_| {
        projection_diagnostic(
            IntersectionProjectionStage::PCurveStartEvaluation,
            Some(range.0),
            None,
            None,
            options.parameter_tolerance,
        )
    })?;
    let raw_end = pcurve.evaluate(range.1).map_err(|_| {
        projection_diagnostic(
            IntersectionProjectionStage::PCurveEndEvaluation,
            Some(range.1),
            None,
            None,
            options.parameter_tolerance,
        )
    })?;
    let mut start_uv = match start_anchor.surface_parameter {
        Some(value) => value,
        None => surface
            .project(
                start_anchor.point,
                certified_surface_projection_tolerance(
                    start_anchor.point,
                    options.surface_tolerance,
                ),
            )
            .map_err(|_| {
                projection_diagnostic(
                    IntersectionProjectionStage::StartAnchorInverse,
                    Some(range.0),
                    Some(start_anchor.point),
                    None,
                    certified_surface_projection_tolerance(
                        start_anchor.point,
                        options.surface_tolerance,
                    ),
                )
            })?,
    };
    let mut end_uv = match end_anchor.surface_parameter {
        Some(value) => value,
        None => surface
            .project(
                end_anchor.point,
                certified_surface_projection_tolerance(end_anchor.point, options.surface_tolerance),
            )
            .map_err(|_| {
                projection_diagnostic(
                    IntersectionProjectionStage::EndAnchorInverse,
                    Some(range.1),
                    Some(end_anchor.point),
                    None,
                    certified_surface_projection_tolerance(
                        end_anchor.point,
                        options.surface_tolerance,
                    ),
                )
            })?,
    };
    start_uv[0] = unwrap_periodic_near(start_uv[0], raw_start[0], surface.u_period());
    end_uv[0] = unwrap_periodic_near(end_uv[0], raw_end[0], surface.u_period());
    let parameter_budget = parameter_distance(raw_start, start_uv)
        .max(parameter_distance(raw_end, end_uv))
        .max(options.parameter_tolerance);
    crate::exact_planar_pcurve::endpoint_anchor::anchor_parameter_endpoints(
        pcurve,
        range,
        start_uv,
        end_uv,
        parameter_budget,
    )
    .map_err(|_| {
        projection_diagnostic(
            IntersectionProjectionStage::EndpointRewrite,
            None,
            None,
            None,
            parameter_budget,
        )
    })
}

fn parameter_distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    (first[0] - second[0]).hypot(first[1] - second[1])
}
