//! 两边 setback 的三次有理三角 G1 几何与齐次导数证书。

extern crate alloc;

use rcmg_core::XYZ;
use rcmg_surface::RationalTriangularBezierSurface;

use crate::ExactFeatureError;

use super::super::super::kernel;

const DEGREE: usize = 3;

#[cfg(test)]
mod tests;

/// 三条边控制网与三角补片共享的精确几何。
pub(super) struct G1SetbackTransition {
    pub(super) surface: RationalTriangularBezierSurface,
    pub(super) connectors: [[XYZ<f32>; 4]; 2],
    pub(super) connector_weights: [[f32; 4]; 2],
    pub(super) arc: [XYZ<f32>; 4],
    pub(super) arc_weights: [f32; 4],
    pub(super) certificate: G1SetbackCertificate,
}

/// 可独立审计的边界及跨界导数兼容证书。
#[derive(Debug, Clone, Copy)]
pub(super) struct G1SetbackCertificate {
    pub(super) tangent_intersection_residual: f32,
    pub(super) maximum_plane_layer_residual: f32,
    pub(super) maximum_sphere_polar_residual: f32,
    pub(super) sphere_midpoint_derivative_ratio: f32,
}

#[derive(Clone, Copy)]
pub(super) struct G1SetbackInput {
    pub(super) center: XYZ<f32>,
    pub(super) radius: f32,
    pub(super) closure_axis: XYZ<f32>,
    pub(super) corner: XYZ<f32>,
    pub(super) setback: XYZ<f32>,
    /// 顺序分别对应 canonical V、U 顶点。
    pub(super) arc_endpoints: [XYZ<f32>; 2],
    pub(super) outer_normals: [XYZ<f32>; 2],
    pub(super) tolerance: f32,
}

impl G1SetbackTransition {
    pub(super) fn build(input: G1SetbackInput) -> Result<Self, ExactFeatureError> {
        let axis = unit(input.closure_axis, input.tolerance)?;
        if !input.radius.is_finite() || input.radius <= input.tolerance {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_RADIUS",
                "setback 半径必须是大于容差的有限值",
            ));
        }
        let radial = input
            .arc_endpoints
            .map(|point| (point - input.center) / input.radius);
        if radial
            .iter()
            .any(|value| (value.length() - 1.0).abs() > input.tolerance * 8.0)
        {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_RADIUS",
                "setback 圆弧端点没有落在 rolling-ball 球面",
            ));
        }
        if radial
            .iter()
            .any(|value| value.dot(axis).abs() > input.tolerance * 8.0)
        {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_SECTION",
                "setback 圆弧端点不在 closure 轴正交截面",
            ));
        }
        let angle = axis
            .dot(radial[0].cross(radial[1]))
            .atan2(radial[0].dot(radial[1]));
        let conic_weight = (angle * 0.5).cos();
        if angle.abs() <= input.tolerance
            || angle.abs() >= core::f32::consts::PI - input.tolerance
            || conic_weight <= input.tolerance
        {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_ARC",
                "setback G1 子集要求非退化且小于半圆的凸圆弧",
            ));
        }
        let middle_direction = unit(radial[0] + radial[1], input.tolerance)?;
        let tangent_intersection = input.center + middle_direction * (input.radius / conic_weight);
        let tangent_intersection_residual = (tangent_intersection - input.setback).length();
        if tangent_intersection_residual > input.tolerance * 16.0 {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_BOUNDARY",
                "closure setback 点不是球面圆弧两端切线的唯一交点",
            ));
        }
        let elevated_weight = (1.0 + 2.0 * conic_weight) / 3.0;
        let first_arc_control = (input.arc_endpoints[0] + input.setback * (2.0 * conic_weight))
            / (1.0 + 2.0 * conic_weight);
        let second_arc_control = (input.setback * (2.0 * conic_weight) + input.arc_endpoints[1])
            / (1.0 + 2.0 * conic_weight);
        let connectors = [
            [
                input.setback,
                input.setback,
                input.arc_endpoints[0],
                input.arc_endpoints[0],
            ],
            [
                input.setback,
                input.setback,
                input.arc_endpoints[1],
                input.arc_endpoints[1],
            ],
        ];
        let connector_weights = [[1.0; 4]; 2];
        let arc = [
            input.arc_endpoints[0],
            first_arc_control,
            second_arc_control,
            input.arc_endpoints[1],
        ];
        let arc_weights = [1.0, elevated_weight, elevated_weight, 1.0];
        let controls = alloc::vec![
            input.setback,
            input.setback,
            input.arc_endpoints[0],
            input.arc_endpoints[0],
            input.setback,
            input.corner,
            first_arc_control,
            input.arc_endpoints[1],
            second_arc_control,
            input.arc_endpoints[1],
        ];
        let weights = alloc::vec![
            1.0,
            1.0,
            1.0,
            1.0,
            1.0,
            conic_weight,
            elevated_weight,
            1.0,
            elevated_weight,
            1.0,
        ];
        let surface = RationalTriangularBezierSurface::new(DEGREE, controls, weights)
            .map_err(|_| kernel("FILLET_CORNER_SETBACK_G1_SURFACE", "有理三角控制网无效"))?;
        let maximum_plane_layer_residual =
            certify_plane_layers(&surface, input.corner, input.outer_normals, input.tolerance)?;
        let maximum_sphere_polar_residual = certify_sphere_polar(
            input.center,
            input.radius,
            arc,
            arc_weights,
            [input.arc_endpoints[0], input.corner, input.arc_endpoints[1]],
            [1.0, conic_weight, 1.0],
            input.tolerance,
        )?;
        let setback_depth = (input.setback - input.corner).dot(axis);
        let sphere_midpoint_derivative_ratio =
            3.0 * conic_weight * setback_depth / (input.radius * (1.0 + conic_weight));
        if setback_depth <= input.tolerance
            || !sphere_midpoint_derivative_ratio.is_finite()
            || sphere_midpoint_derivative_ratio <= input.tolerance
        {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_DERIVATIVE",
                "开放公共边的跨界导数比例没有保持严格正号",
            ));
        }
        surface.normal(1.0 / 3.0, 1.0 / 3.0).map_err(|_| {
            kernel(
                "FILLET_CORNER_SETBACK_G1_JACOBIAN",
                "补片内部 Jacobian 退化",
            )
        })?;
        Ok(Self {
            surface,
            connectors,
            connector_weights,
            arc,
            arc_weights,
            certificate: G1SetbackCertificate {
                tangent_intersection_residual,
                maximum_plane_layer_residual,
                maximum_sphere_polar_residual,
                sphere_midpoint_derivative_ratio,
            },
        })
    }
}

fn certify_plane_layers(
    surface: &RationalTriangularBezierSurface,
    plane_origin: XYZ<f32>,
    normals: [XYZ<f32>; 2],
    tolerance: f32,
) -> Result<f32, ExactFeatureError> {
    let controls = surface.control_points();
    let first_layer = [0, 1, 2, 3, 4, 5, 6];
    let second_layer = [0, 4, 7, 9, 1, 5, 8];
    let mut maximum = 0.0_f32;
    for (normal, layer) in normals.into_iter().zip([first_layer, second_layer]) {
        let normal = unit(normal, tolerance)?;
        for index in layer {
            maximum = maximum.max((controls[index] - plane_origin).dot(normal).abs());
        }
    }
    if maximum > tolerance * 16.0 {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_G1_SUPPORT",
            "三角补片的边界层控制点没有位于对应支撑平面",
        ));
    }
    Ok(maximum)
}

fn certify_sphere_polar(
    center: XYZ<f32>,
    radius: f32,
    boundary: [XYZ<f32>; 4],
    boundary_weights: [f32; 4],
    adjacent: [XYZ<f32>; 3],
    adjacent_weights: [f32; 3],
    tolerance: f32,
) -> Result<f32, ExactFeatureError> {
    let mut maximum = 0.0_f32;
    for degree_five_index in 0_usize..=5 {
        let mut coefficient = 0.0;
        for boundary_index in 0_usize..=3 {
            let Some(adjacent_index) = degree_five_index.checked_sub(boundary_index) else {
                continue;
            };
            if adjacent_index > 2 {
                continue;
            }
            let factor = binomial(3, boundary_index) * binomial(2, adjacent_index)
                / binomial(5, degree_five_index);
            coefficient += factor
                * sphere_polar(
                    center,
                    radius,
                    boundary[boundary_index],
                    boundary_weights[boundary_index],
                    adjacent[adjacent_index],
                    adjacent_weights[adjacent_index],
                );
        }
        maximum = maximum.max(coefficient.abs() / (radius * radius));
    }
    if maximum > tolerance * 16.0 {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_G1_SPHERE",
            "球面公共边的齐次极化跨界导数条件不成立",
        ));
    }
    Ok(maximum)
}

fn sphere_polar(
    center: XYZ<f32>,
    radius: f32,
    first: XYZ<f32>,
    first_weight: f32,
    second: XYZ<f32>,
    second_weight: f32,
) -> f32 {
    let first_numerator = (first - center) * first_weight;
    let second_numerator = (second - center) * second_weight;
    first_numerator.dot(second_numerator) - radius * radius * first_weight * second_weight
}

fn binomial(degree: usize, index: usize) -> f32 {
    match (degree, index) {
        (2, 0 | 2) | (3, 0 | 3) | (5, 0 | 5) => 1.0,
        (2, 1) => 2.0,
        (3, 1 | 2) => 3.0,
        (5, 1 | 4) => 5.0,
        (5, 2 | 3) => 10.0,
        _ => 0.0,
    }
}

fn unit(value: XYZ<f32>, tolerance: f32) -> Result<XYZ<f32>, ExactFeatureError> {
    if value.length() <= tolerance {
        Err(kernel(
            "FILLET_CORNER_SETBACK_G1_DIRECTION",
            "setback G1 方向退化",
        ))
    } else {
        Ok(value.normalize())
    }
}
