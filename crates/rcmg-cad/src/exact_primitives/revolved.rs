//! 旋转类精确基本体。

extern crate alloc;

use alloc::{format, vec, vec::Vec};
use core::f32::consts::{PI, TAU};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry};

use crate::{ExactProfileEdge, ExactProfileLoop, revolve_exact_regions};

use super::profile::{line_edge, polyline_loop, region};
use super::types::{non_negative, perpendicular, positive, unit};
use super::{ExactPrimitiveError, ExactPrimitiveFactory, ExactPrimitiveOptions};

impl ExactPrimitiveFactory {
    /// 构造封闭圆柱；`origin` 是起始端面中心。
    pub fn cylinder(
        origin: XYZ<f32>,
        axis_direction: XYZ<f32>,
        radius: f32,
        height: f32,
        options: ExactPrimitiveOptions,
    ) -> Result<BRepTopology, ExactPrimitiveError> {
        Self::frustum(origin, axis_direction, radius, radius, height, options)
    }

    /// 构造贯通空心圆柱。
    pub fn hollow_cylinder(
        origin: XYZ<f32>,
        axis_direction: XYZ<f32>,
        inner_radius: f32,
        outer_radius: f32,
        height: f32,
        options: ExactPrimitiveOptions,
    ) -> Result<BRepTopology, ExactPrimitiveError> {
        if !positive(inner_radius)
            || !positive(outer_radius)
            || inner_radius >= outer_radius
            || !positive(height)
        {
            return Err(ExactPrimitiveError::InvalidDimensions);
        }
        let (axis, radial, options) = axes(axis_direction, options)?;
        let profile = polyline_loop(
            "hollow_cylinder/profile",
            &[
                origin + radial * inner_radius,
                origin + radial * outer_radius,
                origin + radial * outer_radius + axis * height,
                origin + radial * inner_radius + axis * height,
            ],
        );
        revolve(origin, axis, radial, profile, options)
    }

    /// 构造圆台；`top_radius` 为零时得到圆锥。
    pub fn frustum(
        origin: XYZ<f32>,
        axis_direction: XYZ<f32>,
        bottom_radius: f32,
        top_radius: f32,
        height: f32,
        options: ExactPrimitiveOptions,
    ) -> Result<BRepTopology, ExactPrimitiveError> {
        if !positive(bottom_radius) || !non_negative(top_radius) || !positive(height) {
            return Err(ExactPrimitiveError::InvalidDimensions);
        }
        let (axis, radial, options) = axes(axis_direction, options)?;
        let mut points = vec![origin, origin + radial * bottom_radius];
        points.push(origin + axis * height + radial * top_radius);
        if top_radius > options.tolerance {
            points.push(origin + axis * height);
        }
        let profile = polyline_loop("frustum/profile", &points);
        revolve(origin, axis, radial, profile, options)
    }

    /// 构造球体；`center` 是球心。
    pub fn sphere(
        center: XYZ<f32>,
        axis_direction: XYZ<f32>,
        radius: f32,
        options: ExactPrimitiveOptions,
    ) -> Result<BRepTopology, ExactPrimitiveError> {
        if !positive(radius) {
            return Err(ExactPrimitiveError::InvalidDimensions);
        }
        let (axis, radial, options) = axes(axis_direction, options)?;
        let south = center - axis * radius;
        let equator = center + radial * radius;
        let north = center + axis * radius;
        let normal = radial.cross(axis);
        let support = CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction: -axis,
            radius,
            start_angle: 0.0,
            end_angle: PI,
        };
        let profile = ExactProfileLoop {
            source_name: "sphere/profile".into(),
            edges: vec![
                ExactProfileEdge {
                    source_name: "sphere/profile/south".into(),
                    start: south,
                    end: equator,
                    curve: support.clone(),
                    parameter_range: (0.0, PI * 0.5),
                },
                ExactProfileEdge {
                    source_name: "sphere/profile/north".into(),
                    start: equator,
                    end: north,
                    curve: support,
                    parameter_range: (PI * 0.5, PI),
                },
                line_edge("sphere/profile/axis".into(), north, south),
            ],
        };
        revolve(center, axis, radial, profile, options)
    }

    /// 构造环面实体。
    pub fn torus(
        center: XYZ<f32>,
        axis_direction: XYZ<f32>,
        major_radius: f32,
        minor_radius: f32,
        options: ExactPrimitiveOptions,
    ) -> Result<BRepTopology, ExactPrimitiveError> {
        if !positive(major_radius) || !positive(minor_radius) || minor_radius >= major_radius {
            return Err(ExactPrimitiveError::InvalidDimensions);
        }
        let (axis, radial, options) = axes(axis_direction, options)?;
        let profile_center = center + radial * major_radius;
        let top = profile_center + axis * minor_radius;
        let bottom = profile_center - axis * minor_radius;
        let normal = axis.cross(radial);
        let arc = |name: &str, start, end, reference_direction| ExactProfileEdge {
            source_name: name.into(),
            start,
            end,
            curve: CurveGeometry::CircularArc {
                center: profile_center,
                normal,
                reference_direction,
                radius: minor_radius,
                start_angle: 0.0,
                end_angle: PI,
            },
            parameter_range: (0.0, PI),
        };
        let profile = ExactProfileLoop {
            source_name: "torus/profile".into(),
            edges: vec![
                arc("torus/profile/outer", top, bottom, axis),
                arc("torus/profile/inner", bottom, top, -axis),
            ],
        };
        revolve(center, axis, radial, profile, options)
    }
}

fn axes(
    direction: XYZ<f32>,
    options: ExactPrimitiveOptions,
) -> Result<(XYZ<f32>, XYZ<f32>, ExactPrimitiveOptions), ExactPrimitiveError> {
    let options = options.validate()?;
    let axis = unit(direction).ok_or(ExactPrimitiveError::InvalidFrame)?;
    Ok((axis, perpendicular(axis), options))
}

fn revolve(
    origin: XYZ<f32>,
    axis: XYZ<f32>,
    radial: XYZ<f32>,
    profile: ExactProfileLoop,
    options: ExactPrimitiveOptions,
) -> Result<BRepTopology, ExactPrimitiveError> {
    let region = region("exact_primitive", profile, Vec::new());
    let mut topology = revolve_exact_regions(
        &[region],
        origin,
        axis,
        radial,
        origin,
        axis,
        TAU,
        options.tolerance,
    )
    .map_err(ExactPrimitiveError::Kernel)?
    .topology;
    crate::exact_revolved_line_canonicalization::canonicalize_revolved_line_surfaces(
        &mut topology,
        options.tolerance,
    )
    .map_err(ExactPrimitiveError::Kernel)?;
    rcmg_topo::compact_exact_solid_brep(&mut topology).map_err(|error| {
        ExactPrimitiveError::InvalidTopology(format!("旋转实体拓扑压实失败：{error}"))
    })?;
    topology
        .validate()
        .map_err(|error| ExactPrimitiveError::InvalidTopology(format!("{error:?}")))?;
    Ok(topology)
}
