//! 三维解析交线到解析曲面 p-curve 的自适应投影。

extern crate alloc;

mod affine_curve_extrusion;
mod circular_isoparametric;
pub(crate) use circular_isoparametric::exact_extrusion_circle;

use alloc::boxed::Box;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, ParametricCurve2D};

use crate::exact_intersection_materialize::{
    IntersectionProjectionDiagnostic, IntersectionProjectionStage,
};
use crate::exact_intersection_trim::FaceParameterization;
use crate::{
    ExactAnalyticSurface, IntersectionMaterializeError, IntersectionMaterializeOptions,
    exact_numeric_tolerance::{
        certified_projection_residual_limit, certified_surface_projection_tolerance,
    },
    exact_parameter_geometry::unwrap_periodic_near,
};

mod adaptive;
mod endpoint_anchors;

use adaptive::{
    ProjectionInterval, ProjectionSubdivisionContext, approximation_tolerance, project_subdivide,
};
pub(crate) use endpoint_anchors::{
    ProjectionEndpointAnchor, projected_pcurve_with_endpoints_parameterized,
};

mod seed_parameters;

use seed_parameters::projection_seed_parameters;

pub(crate) fn projected_pcurve(
    curve: &CurveGeometry,
    range: (f32, f32),
    surface: ExactAnalyticSurface,
    options: IntersectionMaterializeOptions,
) -> Result<ParametricCurve2D, IntersectionMaterializeError> {
    projected_pcurve_parameterized(
        curve,
        range,
        FaceParameterization::analytic(surface),
        options,
    )
}

pub(crate) fn projected_pcurve_parameterized(
    curve: &CurveGeometry,
    range: (f32, f32),
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Result<ParametricCurve2D, IntersectionMaterializeError> {
    if let Some(endpoints) = affine_line_endpoints(curve, range) {
        if let Some(pcurve) = affine_curve_extrusion::project_generator_line(
            endpoints,
            range,
            surface,
            options.surface_tolerance,
        ) {
            return Ok(pcurve);
        }
        if surface.is_line_curve_extrusion() {
            let start = project(curve, range.0, surface, options)?;
            let end = project(curve, range.1, surface, options)?;
            return Ok(parameter_line(start, end, range));
        }
    }
    if let Some(pcurve) =
        circular_isoparametric::project_isoparametric_circle(curve, range, surface, options)
    {
        return Ok(pcurve);
    }
    if surface.uses_analytic_parameter_coordinates()
        && let Some(ExactAnalyticSurface::Plane(plane)) = surface.analytic_support()
    {
        match crate::exact_planar_pcurve::project_planar_curve(
            curve,
            range,
            plane,
            options.surface_tolerance,
        ) {
            Ok(pcurve) => return Ok(pcurve),
            Err(crate::exact_planar_pcurve::PlanarPCurveError::UnsupportedCurve) => {}
            Err(error) => return Err(IntersectionMaterializeError::PlanarProjection(error)),
        }
    }
    let seed_parameters = projection_seed_parameters(range);
    let start_uv = project(curve, range.0, surface, options)?;
    let mut parameters = alloc::vec![range.0];
    let mut points = alloc::vec![start_uv];
    // 先以连续短弧展开周期，再自适应细分；不能把整圈终点折回起点。
    let mut previous_parameter = range.0;
    let mut previous_uv = start_uv;
    for parameter in seed_parameters.into_iter().skip(1) {
        let mut uv = project(curve, parameter, surface, options)?;
        uv[0] = unwrap_periodic_near(uv[0], previous_uv[0], surface.u_period());
        project_subdivide(
            ProjectionSubdivisionContext {
                curve,
                surface,
                options,
            },
            ProjectionInterval {
                start: previous_parameter,
                end: parameter,
                start_uv: previous_uv,
                end_uv: uv,
                depth: 0,
            },
            &mut parameters,
            &mut points,
        )?;
        previous_parameter = parameter;
        previous_uv = uv;
    }
    Ok(ParametricCurve2D::AdaptivePolyline {
        parameters,
        points,
        max_deviation: approximation_tolerance(options),
    })
}

/// 投影交线并把参数端点锚定到已经通过三维边界恢复校验的拓扑顶点。
#[allow(dead_code, reason = "保留 ExactAnalyticSurface 内部兼容入口")]
pub(crate) fn projected_pcurve_with_endpoints(
    curve: &CurveGeometry,
    range: (f32, f32),
    surface: ExactAnalyticSurface,
    start_anchor: XYZ<f32>,
    end_anchor: XYZ<f32>,
    endpoint_tolerance: f32,
    options: IntersectionMaterializeOptions,
) -> Result<ParametricCurve2D, IntersectionMaterializeError> {
    projected_pcurve_with_endpoints_parameterized(
        curve,
        range,
        FaceParameterization::analytic(surface),
        ProjectionEndpointAnchor {
            point: start_anchor,
            surface_parameter: None,
        },
        ProjectionEndpointAnchor {
            point: end_anchor,
            surface_parameter: None,
        },
        endpoint_tolerance,
        options,
    )
}

fn parameter_line(start: [f32; 2], end: [f32; 2], range: (f32, f32)) -> ParametricCurve2D {
    let inverse = 1.0 / (range.1 - range.0);
    let direction = [(end[0] - start[0]) * inverse, (end[1] - start[1]) * inverse];
    ParametricCurve2D::Line {
        origin: [
            start[0] - direction[0] * range.0,
            start[1] - direction[1] * range.0,
        ],
        direction,
    }
}

/// 识别保持原生参数仿射的一维直线表示。
fn affine_line_endpoints(curve: &CurveGeometry, range: (f32, f32)) -> Option<(XYZ<f32>, XYZ<f32>)> {
    let affine = match curve {
        CurveGeometry::Line { .. } => true,
        CurveGeometry::Nurbs(curve) => {
            curve.degree() == 1
                && curve.control_points().len() == 2
                && curve.weights().len() == 2
                && (curve.weights()[0] - curve.weights()[1]).abs()
                    <= f32::EPSILON * curve.weights()[0].abs().max(1.0)
        }
        _ => false,
    };
    affine.then(|| {
        (
            rcmg_topo::evaluate_curve(curve, range.0),
            rcmg_topo::evaluate_curve(curve, range.1),
        )
    })
}

fn project(
    curve: &CurveGeometry,
    parameter: f32,
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Result<[f32; 2], IntersectionMaterializeError> {
    let point = rcmg_topo::evaluate_curve(curve, parameter);
    let projection_tolerance =
        certified_surface_projection_tolerance(point, options.surface_tolerance);
    let uv = surface.project(point, projection_tolerance).map_err(|_| {
        projection_diagnostic(
            IntersectionProjectionStage::CurveSampleInverse,
            Some(parameter),
            Some(point),
            None,
            projection_tolerance,
        )
    })?;
    let evaluated = surface.evaluate(uv);
    let residual = (evaluated - point).length();
    let residual_limit =
        certified_projection_residual_limit(point, evaluated, options.surface_tolerance);
    if residual > residual_limit {
        return Err(projection_diagnostic(
            IntersectionProjectionStage::CurveSampleResidual,
            Some(parameter),
            Some(point),
            Some(residual),
            residual_limit,
        ));
    }
    Ok(uv)
}

pub(crate) fn projection_diagnostic(
    stage: IntersectionProjectionStage,
    parameter: Option<f32>,
    point: Option<XYZ<f32>>,
    residual: Option<f32>,
    tolerance: f32,
) -> IntersectionMaterializeError {
    IntersectionMaterializeError::ProjectionDiagnostic(Box::new(IntersectionProjectionDiagnostic {
        stage,
        parameter_bits: parameter.map(f32::to_bits),
        point_bits: point.map(|value| [value.x.to_bits(), value.y.to_bits(), value.z.to_bits()]),
        residual_bits: residual.map(f32::to_bits),
        tolerance_bits: tolerance.to_bits(),
    }))
}

#[cfg(test)]
mod approximation_budget_tests {
    use super::approximation_tolerance;
    use crate::IntersectionMaterializeOptions;

    #[test]
    fn tessellation_reserves_parameter_budget_for_downstream_certification() {
        let options = IntersectionMaterializeOptions {
            parameter_tolerance: 1.0e-6,
            ..IntersectionMaterializeOptions::default()
        };

        assert_eq!(approximation_tolerance(options), 2.5e-7);
    }
}

#[cfg(test)]
mod tests;
