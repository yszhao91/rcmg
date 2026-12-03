//! 旋转最小化标架驱动的开放扫掠曲面。

use alloc::{boxed::Box, vec::Vec};
use core::f32::consts::TAU;

use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, CurveGeometry, SurfaceGeometry, SweepFrame, SweepLaw, evaluate_sweep_frame,
};

use super::{
    ExactOpenSurfaceResult, ExactSurfaceProfile, StripBuildRequest, add_strip, endpoints,
    finish_shell, transform_curve, validate,
};

/// 沿共享精确路径扫掠一组母线，每条母线形成独立开放壳。
pub fn sweep_open_profiles(
    profiles: &[ExactSurfaceProfile],
    law: SweepLaw,
    path_closed: bool,
    tolerance: f32,
) -> Result<ExactOpenSurfaceResult, &'static str> {
    validate(profiles, tolerance)?;
    validate_law(&law, path_closed, tolerance)?;
    let start_frame = evaluate_sweep_frame(&law, law.path_parameter_range.0);
    let end_frame = evaluate_sweep_frame(&law, law.path_parameter_range.1);
    let mut topology = BRepTopology::new();
    let mut provenance = Vec::new();
    for world_profile in profiles {
        let local = local_profile(world_profile, start_frame)?;
        let (local_start, local_end) = endpoints(&local, tolerance)?;
        if local_start.z.abs() > tolerance || local_end.z.abs() > tolerance {
            return Err("开放扫掠母线端点不在路径起始法平面内");
        }
        let start = place(start_frame, local_start);
        let end = place(start_frame, local_end);
        let top_start = if path_closed {
            start
        } else {
            place(end_frame, local_start)
        };
        let top_end = if path_closed {
            end
        } else {
            place(end_frame, local_end)
        };
        let base_curve = place_curve(&local.curve, start_frame);
        let top_curve = if path_closed {
            base_curve.clone()
        } else {
            place_curve(&local.curve, end_frame)
        };
        let face = add_strip(
            &mut topology,
            StripBuildRequest {
                profile: &local,
                start,
                end,
                top_start,
                top_end,
                base_curve,
                top_curve,
                surface: SurfaceGeometry::CurveSweep {
                    profile: local.curve.clone(),
                    profile_parameter_range: local.parameter_range,
                    law: law.clone(),
                },
                start_rail_curve: CurveGeometry::SweepRail {
                    law: Box::new(law.clone()),
                    profile_offset: local_start,
                },
                end_rail_curve: CurveGeometry::SweepRail {
                    law: Box::new(law.clone()),
                    profile_offset: local_end,
                },
                surface_profile_range: local.parameter_range,
                sweep_range: law.path_parameter_range,
                periodic: path_closed,
                tolerance,
            },
            &mut provenance,
        )?;
        finish_shell(&mut topology, &local, face, &mut provenance);
    }
    topology
        .validate()
        .map_err(|_| "开放扫掠曲面拓扑引用无效")?;
    Ok(ExactOpenSurfaceResult {
        topology,
        provenance,
    })
}

fn validate_law(law: &SweepLaw, closed: bool, tolerance: f32) -> Result<(), &'static str> {
    let (start, end) = law.path_parameter_range;
    if !start.is_finite()
        || !end.is_finite()
        || (end - start).abs() <= tolerance
        || !law.twist_radians.is_finite()
        || !law.start_scale.is_finite()
        || !law.end_scale.is_finite()
        || law.start_scale <= 0.0
        || law.end_scale <= 0.0
    {
        return Err("开放扫掠路径参数、扭转或缩放规律无效");
    }
    if closed {
        if (law.start_scale - law.end_scale).abs() > tolerance {
            return Err("闭合开放扫掠要求首尾比例一致");
        }
        let turns = law.twist_radians / TAU;
        if (turns - turns.round()).abs() > 1.0e-5 {
            return Err("闭合开放扫掠要求扭转为整周");
        }
        let first = evaluate_sweep_frame(law, start);
        let last = evaluate_sweep_frame(law, end);
        if (first.origin - last.origin).length() > tolerance
            || first.x_axis.dot(last.x_axis) < 1.0 - 1.0e-4
        {
            return Err("闭合开放扫掠路径标架不闭合");
        }
    }
    Ok(())
}

fn local_profile(
    profile: &ExactSurfaceProfile,
    frame: SweepFrame,
) -> Result<ExactSurfaceProfile, &'static str> {
    let curve = transform_curve(
        &profile.curve,
        |point| local_point(point, frame),
        |vector| local_vector(vector, frame),
    );
    Ok(ExactSurfaceProfile {
        source_name: profile.source_name.clone(),
        curve,
        parameter_range: profile.parameter_range,
        closed: profile.closed,
    })
}

fn place_curve(curve: &CurveGeometry, frame: SweepFrame) -> CurveGeometry {
    match curve {
        CurveGeometry::Nurbs(value) => {
            CurveGeometry::Nurbs(value.transformed(|point| place(frame, point)))
        }
        CurveGeometry::Line { start, end } => CurveGeometry::Line {
            start: place(frame, *start),
            end: place(frame, *end),
        },
        CurveGeometry::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: place(frame, *center),
            normal: frame.tangent,
            reference_direction: frame.x_axis,
            radius: *radius * frame.scale,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: place(frame, *center),
            normal: place_vector(frame, *normal),
            reference_direction: place_vector(frame, *reference_direction),
            radius: *radius * frame.scale,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::SweepRail {
            law,
            profile_offset,
        } => CurveGeometry::SweepRail {
            law: law.clone(),
            profile_offset: place(frame, *profile_offset),
        },
        CurveGeometry::LoftRail {
            section_points,
            closed,
            smooth,
        } => CurveGeometry::LoftRail {
            section_points: section_points
                .iter()
                .map(|point| place(frame, *point))
                .collect(),
            closed: *closed,
            smooth: *smooth,
        },
    }
}

fn local_point(point: XYZ<f32>, frame: SweepFrame) -> XYZ<f32> {
    let value = point - frame.origin;
    XYZ::new(
        value.dot(frame.x_axis) / frame.scale,
        value.dot(frame.y_axis) / frame.scale,
        value.dot(frame.tangent),
    )
}

fn local_vector(value: XYZ<f32>, frame: SweepFrame) -> XYZ<f32> {
    XYZ::new(
        value.dot(frame.x_axis),
        value.dot(frame.y_axis),
        value.dot(frame.tangent),
    )
}

fn place(frame: SweepFrame, point: XYZ<f32>) -> XYZ<f32> {
    frame.origin
        + frame.x_axis * (point.x * frame.scale)
        + frame.y_axis * (point.y * frame.scale)
        + frame.tangent * point.z
}

fn place_vector(frame: SweepFrame, value: XYZ<f32>) -> XYZ<f32> {
    frame.x_axis * value.x + frame.y_axis * value.y + frame.tangent * value.z
}
