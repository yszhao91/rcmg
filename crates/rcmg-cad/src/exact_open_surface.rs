//! 解析曲线驱动的开放曲面 B-Rep 公共构造器。

extern crate alloc;

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::f32::consts::TAU;

use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, FaceId, OrientedEdge, ShellId, SurfaceGeometry,
    evaluate_curve,
};

mod loft;
mod sweep;

pub use loft::{ExactSurfaceLoftSection, loft_open_profiles};
pub use sweep::sweep_open_profiles;

/// 一条用于生成开放曲面的精确母线。
#[derive(Debug, Clone)]
pub struct ExactSurfaceProfile {
    /// 跨文档重建稳定的来源名称。
    pub source_name: String,
    /// 解析或 NURBS 支撑曲线。
    pub curve: CurveGeometry,
    /// 支撑曲线原生参数范围。
    pub parameter_range: (f32, f32),
    /// 首尾是否拓扑闭合。
    pub closed: bool,
}

/// 开放曲面结果中的稳定拓扑元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenSurfaceElement {
    #[doc = "边子形状或结果元素。"]
    Edge(EdgeId),
    #[doc = "面子形状或结果元素。"]
    Face(FaceId),
    #[doc = "壳子形状、抽壳特征或结果元素。"]
    Shell(ShellId),
}

/// 开放曲面的拓扑命名来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenSurfaceProvenance {
    /// 来源输入的稳定名称。
    pub source_name: String,
    /// 元素在操作结果中的语义角色。
    pub role: String,
    /// 来源记录所指向的结果元素。
    pub element: OpenSurfaceElement,
}

/// 一个或多个开放壳及稳定来源映射。
#[derive(Debug, Clone)]
pub struct ExactOpenSurfaceResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 结果拓扑的稳定来源记录。
    pub provenance: Vec<OpenSurfaceProvenance>,
}

/// 沿固定向量拉伸任意解析母线，每条母线生成一个开放壳。
pub fn extrude_open_profiles(
    profiles: &[ExactSurfaceProfile],
    direction: XYZ<f32>,
    tolerance: f32,
) -> Result<ExactOpenSurfaceResult, &'static str> {
    validate(profiles, tolerance)?;
    if !finite(direction) || direction.length() <= tolerance {
        return Err("开放拉伸曲面的方向退化");
    }
    let mut topology = BRepTopology::new();
    let mut provenance = Vec::new();
    for profile in profiles {
        let (start, end) = endpoints(profile, tolerance)?;
        let top_curve = translate_curve(&profile.curve, direction);
        let surface = SurfaceGeometry::CurveExtrusion {
            profile: profile.curve.clone(),
            direction,
        };
        let face = add_strip(
            &mut topology,
            StripBuildRequest {
                profile,
                start,
                end,
                top_start: start + direction,
                top_end: end + direction,
                base_curve: profile.curve.clone(),
                top_curve,
                surface,
                start_rail_curve: CurveGeometry::Line {
                    start,
                    end: start + direction,
                },
                end_rail_curve: CurveGeometry::Line {
                    start: end,
                    end: end + direction,
                },
                surface_profile_range: profile.parameter_range,
                sweep_range: (0.0, 1.0),
                periodic: false,
                tolerance,
            },
            &mut provenance,
        )?;
        finish_shell(&mut topology, profile, face, &mut provenance);
    }
    topology
        .validate()
        .map_err(|_| "开放拉伸曲面拓扑引用无效")?;
    Ok(ExactOpenSurfaceResult {
        topology,
        provenance,
    })
}

/// 绕轴旋转任意解析母线，每条母线生成一个开放壳。
pub fn revolve_open_profiles(
    profiles: &[ExactSurfaceProfile],
    axis_origin: XYZ<f32>,
    axis_direction: XYZ<f32>,
    angle: f32,
    tolerance: f32,
) -> Result<ExactOpenSurfaceResult, &'static str> {
    validate(profiles, tolerance)?;
    let axis = unit(axis_direction).ok_or("开放旋转曲面的轴退化")?;
    if !finite(axis_origin)
        || !angle.is_finite()
        || angle.abs() <= tolerance
        || angle.abs() > TAU + tolerance
    {
        return Err("开放旋转曲面的轴或角度无效");
    }
    let full = (angle.abs() - TAU).abs() <= tolerance;
    let mut topology = BRepTopology::new();
    let mut provenance = Vec::new();
    for profile in profiles {
        let (start, end) = endpoints(profile, tolerance)?;
        let middle = evaluate_curve(
            &profile.curve,
            (profile.parameter_range.0 + profile.parameter_range.1) * 0.5,
        );
        if [start, middle, end]
            .iter()
            .all(|point| radial_distance(*point, axis_origin, axis) <= tolerance)
        {
            return Err("开放旋转曲面的母线完全位于旋转轴上");
        }
        let end_start = if full {
            start
        } else {
            rotate(start, axis_origin, axis, angle)
        };
        let end_end = if full {
            end
        } else {
            rotate(end, axis_origin, axis, angle)
        };
        let top_curve = if full {
            profile.curve.clone()
        } else {
            rotate_curve(&profile.curve, axis_origin, axis, angle)
        };
        let surface = SurfaceGeometry::CurveRevolution {
            profile: profile.curve.clone(),
            profile_parameter_range: profile.parameter_range,
            axis_origin,
            axis_direction: axis,
            start_angle: 0.0,
            end_angle: angle,
        };
        let face = add_strip(
            &mut topology,
            StripBuildRequest {
                profile,
                start,
                end,
                top_start: end_start,
                top_end: end_end,
                base_curve: profile.curve.clone(),
                top_curve,
                surface,
                start_rail_curve: orbit(start, axis_origin, axis, angle),
                end_rail_curve: orbit(end, axis_origin, axis, angle),
                surface_profile_range: profile.parameter_range,
                sweep_range: (0.0, angle),
                periodic: full,
                tolerance,
            },
            &mut provenance,
        )?;
        finish_shell(&mut topology, profile, face, &mut provenance);
    }
    topology
        .validate()
        .map_err(|_| "开放旋转曲面拓扑引用无效")?;
    Ok(ExactOpenSurfaceResult {
        topology,
        provenance,
    })
}

struct StripBuildRequest<'a> {
    profile: &'a ExactSurfaceProfile,
    start: XYZ<f32>,
    end: XYZ<f32>,
    top_start: XYZ<f32>,
    top_end: XYZ<f32>,
    base_curve: CurveGeometry,
    top_curve: CurveGeometry,
    surface: SurfaceGeometry,
    start_rail_curve: CurveGeometry,
    end_rail_curve: CurveGeometry,
    surface_profile_range: (f32, f32),
    sweep_range: (f32, f32),
    periodic: bool,
    tolerance: f32,
}

fn add_strip(
    topology: &mut BRepTopology,
    request: StripBuildRequest<'_>,
    provenance: &mut Vec<OpenSurfaceProvenance>,
) -> Result<FaceId, &'static str> {
    let StripBuildRequest {
        profile,
        start,
        end,
        top_start,
        top_end,
        base_curve,
        top_curve,
        surface,
        start_rail_curve,
        end_rail_curve,
        surface_profile_range,
        sweep_range,
        periodic,
        tolerance,
    } = request;
    let base_start = topology.add_vertex(start);
    let base_end = if profile.closed {
        base_start
    } else {
        topology.add_vertex(end)
    };
    let top_start_vertex = if periodic {
        base_start
    } else {
        topology.add_vertex(top_start)
    };
    let top_end_vertex = if profile.closed {
        top_start_vertex
    } else if periodic {
        base_end
    } else {
        topology.add_vertex(top_end)
    };
    let base = topology.add_edge(base_start, base_end, base_curve, profile.parameter_range);
    let top = if periodic {
        base
    } else {
        topology.add_edge(
            top_start_vertex,
            top_end_vertex,
            top_curve,
            profile.parameter_range,
        )
    };
    let start_rail = topology.add_edge(base_start, top_start_vertex, start_rail_curve, sweep_range);
    let end_rail = if profile.closed {
        start_rail
    } else {
        topology.add_edge(base_end, top_end_vertex, end_rail_curve, sweep_range)
    };
    mark_degenerate(topology, start_rail, start, top_start, tolerance);
    mark_degenerate(topology, end_rail, end, top_end, tolerance);
    let face_loop = topology.add_loop(true);
    for edge in [
        OrientedEdge::forward(base),
        OrientedEdge::forward(end_rail),
        OrientedEdge::reversed(top),
        OrientedEdge::reversed(start_rail),
    ] {
        topology.loops[face_loop.0].add_edge(edge);
    }
    let face = topology.add_face(surface, face_loop);
    crate::populate_rectangular_face_pcurves(
        topology,
        face,
        face_loop,
        [
            [surface_profile_range.0, sweep_range.0],
            [surface_profile_range.1, sweep_range.0],
            [surface_profile_range.1, sweep_range.1],
            [surface_profile_range.0, sweep_range.1],
        ],
    )
    .map_err(|_| "开放曲面 p-curve 生成失败")?;
    for (role, edge) in [
        ("profile_start_edge", base),
        ("profile_end_edge", top),
        ("rail_start_edge", start_rail),
        ("rail_end_edge", end_rail),
    ] {
        provenance.push(source(profile, role, OpenSurfaceElement::Edge(edge)));
    }
    provenance.push(source(
        profile,
        "generated_face",
        OpenSurfaceElement::Face(face),
    ));
    Ok(face)
}

fn finish_shell(
    topology: &mut BRepTopology,
    profile: &ExactSurfaceProfile,
    face: FaceId,
    provenance: &mut Vec<OpenSurfaceProvenance>,
) {
    let shell = topology.add_shell(false);
    topology.shells[shell.0].add_face(face);
    provenance.push(source(
        profile,
        "result_open_shell",
        OpenSurfaceElement::Shell(shell),
    ));
}

fn endpoints(
    profile: &ExactSurfaceProfile,
    tolerance: f32,
) -> Result<(XYZ<f32>, XYZ<f32>), &'static str> {
    let start = evaluate_curve(&profile.curve, profile.parameter_range.0);
    let end = evaluate_curve(&profile.curve, profile.parameter_range.1);
    if !finite(start) || !finite(end) {
        return Err("开放曲面母线端点不是有限值");
    }
    if profile.closed && (start - end).length() > tolerance {
        return Err("声明闭合的开放曲面母线首尾不闭合");
    }
    Ok((start, end))
}

fn validate(profiles: &[ExactSurfaceProfile], tolerance: f32) -> Result<(), &'static str> {
    if profiles.is_empty() {
        return Err("开放曲面至少需要一条母线");
    }
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err("开放曲面容差无效");
    }
    for profile in profiles {
        let (a, b) = profile.parameter_range;
        if profile.source_name.trim().is_empty()
            || !a.is_finite()
            || !b.is_finite()
            || (b - a).abs() <= tolerance
        {
            return Err("开放曲面母线名称或参数域无效");
        }
    }
    Ok(())
}

fn translate_curve(curve: &CurveGeometry, offset: XYZ<f32>) -> CurveGeometry {
    transform_curve(curve, |point| point + offset, |vector| vector)
}

fn rotate_curve(
    curve: &CurveGeometry,
    origin: XYZ<f32>,
    axis: XYZ<f32>,
    angle: f32,
) -> CurveGeometry {
    transform_curve(
        curve,
        |point| rotate(point, origin, axis, angle),
        |vector| rotate_vector(vector, axis, angle),
    )
}

fn transform_curve(
    curve: &CurveGeometry,
    point: impl Fn(XYZ<f32>) -> XYZ<f32> + Copy,
    vector: impl Fn(XYZ<f32>) -> XYZ<f32> + Copy,
) -> CurveGeometry {
    match curve {
        CurveGeometry::Nurbs(value) => CurveGeometry::Nurbs(value.transformed(point)),
        CurveGeometry::Line { start, end } => CurveGeometry::Line {
            start: point(*start),
            end: point(*end),
        },
        CurveGeometry::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: point(*center),
            normal: vector(XYZ::new(0.0, 0.0, 1.0)),
            reference_direction: vector(XYZ::new(1.0, 0.0, 0.0)),
            radius: *radius,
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
            center: point(*center),
            normal: vector(*normal),
            reference_direction: vector(*reference_direction),
            radius: *radius,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::SweepRail {
            law,
            profile_offset,
        } => CurveGeometry::SweepRail {
            law: law.clone(),
            profile_offset: point(*profile_offset),
        },
        CurveGeometry::LoftRail {
            section_points,
            closed,
            smooth,
        } => CurveGeometry::LoftRail {
            section_points: section_points.iter().map(|value| point(*value)).collect(),
            closed: *closed,
            smooth: *smooth,
        },
    }
}

fn orbit(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> CurveGeometry {
    let center = origin + axis * (point - origin).dot(axis);
    let radial = point - center;
    CurveGeometry::CircularArc {
        center,
        normal: axis,
        reference_direction: unit(radial).unwrap_or_else(|| perpendicular(axis)),
        radius: radial.length(),
        start_angle: 0.0,
        end_angle: angle,
    }
}

fn source(
    profile: &ExactSurfaceProfile,
    role: &str,
    element: OpenSurfaceElement,
) -> OpenSurfaceProvenance {
    OpenSurfaceProvenance {
        source_name: profile.source_name.clone(),
        role: role.to_string(),
        element,
    }
}

fn mark_degenerate(
    topology: &mut BRepTopology,
    edge: EdgeId,
    start: XYZ<f32>,
    end: XYZ<f32>,
    tolerance: f32,
) {
    if (start - end).length() <= tolerance {
        topology.edges[edge.0].degenerate = true;
    }
}

fn radial_distance(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>) -> f32 {
    let value = point - origin;
    (value - axis * value.dot(axis)).length()
}

fn rotate(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    origin + rotate_vector(point - origin, axis, angle)
}

fn rotate_vector(value: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    value * angle.cos()
        + axis.cross(value) * angle.sin()
        + axis * value.dot(axis) * (1.0 - angle.cos())
}

fn perpendicular(axis: XYZ<f32>) -> XYZ<f32> {
    unit(axis.cross(if axis.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    }))
    .unwrap_or(XYZ::new(0.0, 0.0, 1.0))
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length > 1.0e-12).then(|| value / length)
}
