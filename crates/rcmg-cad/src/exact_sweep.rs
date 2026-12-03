//! 精确截面区域沿程序化路径规律生成 B-Rep 实体。

extern crate alloc;
use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion};
use alloc::{
    boxed::Box,
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::f32::consts::TAU;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, FaceId, FaceOrientation, OrientedEdge, ShellId,
    SurfaceGeometry, SweepFrame, SweepLaw,
};

/// 扫掠生成元素类型。
#[derive(Debug, Clone, Copy)]
pub enum SweptElement {
    /// 顶点。
    Vertex(rcmg_topo::VertexId),
    /// 边。
    Edge(EdgeId),
    /// 面。
    Face(FaceId),
    /// 壳。
    Shell(ShellId),
    /// 实体。
    Solid(usize),
}

/// 来源对象、生成角色与精确元素对应关系。
#[derive(Debug, Clone)]
pub struct SweptProvenance {
    /// 来源稳定名称。
    pub source_name: String,
    /// 生成角色。
    pub role: String,
    /// 精确元素。
    pub element: SweptElement,
}

/// 精确扫掠结果。
#[derive(Debug, Clone)]
pub struct ExactSweepResult {
    /// 权威 B-Rep。
    pub topology: BRepTopology,
    /// 稳定来源映射。
    pub provenance: Vec<SweptProvenance>,
}

/// 精确扫掠请求。
pub struct ExactSweepRequest<'a> {
    /// 待扫掠的精确轮廓区域。
    pub regions: &'a [ExactProfileRegion],
    /// 轮廓平面原点。
    pub profile_origin: XYZ<f32>,
    /// 轮廓平面 U 轴。
    pub profile_u: XYZ<f32>,
    /// 轮廓平面 V 轴。
    pub profile_v: XYZ<f32>,
    /// 路径的稳定来源名称。
    pub path_source: &'a str,
    /// 精确扫掠路径曲线。
    pub path: CurveGeometry,
    /// 路径参数范围。
    pub path_range: (f32, f32),
    /// 路径是否周期闭合。
    pub path_closed: bool,
    /// 起始截面的附加旋转角。
    pub initial_rotation_radians: f32,
    /// 沿路径累计的扭转角。
    pub twist_radians: f32,
    /// 路径终点的轮廓缩放。
    pub end_scale: f32,
    /// 几何与拓扑容差。
    pub tolerance: f32,
}

/// 使用具名请求沿精确路径扫掠一个或多个带孔区域。
pub fn sweep_exact_regions_request(
    request: ExactSweepRequest<'_>,
) -> Result<ExactSweepResult, &'static str> {
    let ExactSweepRequest {
        regions,
        profile_origin,
        profile_u,
        profile_v,
        path_source,
        path,
        path_range,
        path_closed,
        initial_rotation_radians,
        twist_radians,
        end_scale,
        tolerance,
    } = request;
    validate(regions, path_range, twist_radians, end_scale, tolerance)?;
    if !initial_rotation_radians.is_finite() {
        return Err("精确扫掠初始截面转角无效");
    }
    let u = unit(profile_u).ok_or("扫掠截面 U 轴退化")?;
    let v = unit(profile_v).ok_or("扫掠截面 V 轴退化")?;
    let path_start = rcmg_topo::evaluate_curve(&path, path_range.0);
    let tangent = path_tangent(&path, path_range, path_range.0);
    let initial_x = unit(u - tangent * u.dot(tangent))
        .or_else(|| unit(v - tangent * v.dot(tangent)))
        .ok_or("扫掠初始标架退化")?;
    let initial_y = unit(tangent.cross(initial_x)).ok_or("扫掠初始标架副轴退化")?;
    let (sin, cos) = initial_rotation_radians.sin_cos();
    let initial_x = initial_x * cos + initial_y * sin;
    let law = SweepLaw {
        path: Box::new(path),
        path_parameter_range: path_range,
        initial_x_axis: initial_x,
        twist_radians,
        start_scale: 1.0,
        end_scale,
    };
    if path_closed {
        validate_closure(&law, tolerance)?;
    }
    let mut topology = BRepTopology::new();
    let mut provenance = Vec::new();
    for region in regions {
        let center = region_center(region, profile_origin);
        let mut built = Vec::new();
        built.push(build_loop(
            &mut topology,
            SweepLoopBuildRequest {
                profile: &region.outer,
                is_outer: true,
                center,
                u,
                v,
                law: &law,
                path_source,
                closed: path_closed,
                tolerance,
            },
            &mut provenance,
        )?);
        for hole in &region.holes {
            built.push(build_loop(
                &mut topology,
                SweepLoopBuildRequest {
                    profile: hole,
                    is_outer: false,
                    center,
                    u,
                    v,
                    law: &law,
                    path_source,
                    closed: path_closed,
                    tolerance,
                },
                &mut provenance,
            )?);
        }
        let mut faces = built
            .iter()
            .flat_map(|item| item.side_faces.iter().copied())
            .collect::<Vec<_>>();
        if !path_closed {
            let start_frame = rcmg_topo::evaluate_sweep_frame(&law, path_range.0);
            let end_frame = rcmg_topo::evaluate_sweep_frame(&law, path_range.1);
            let start = topology.add_face(plane(start_frame), built[0].start_loop);
            let end = topology.add_face(plane(end_frame), built[0].end_loop);
            topology.faces[start.0].orientation = FaceOrientation::Reversed;
            for item in built.iter().skip(1) {
                topology.faces[start.0].add_inner_loop(item.start_loop);
                topology.faces[end.0].add_inner_loop(item.end_loop);
            }
            crate::populate_planar_face_pcurves(
                &mut topology,
                start,
                start_frame.origin,
                start_frame.x_axis,
                start_frame.y_axis,
                tolerance,
            )
            .map_err(|_| "精确扫掠起始端 p-curve 生成失败")?;
            crate::populate_planar_face_pcurves(
                &mut topology,
                end,
                end_frame.origin,
                end_frame.x_axis,
                end_frame.y_axis,
                tolerance,
            )
            .map_err(|_| "精确扫掠结束端 p-curve 生成失败")?;
            provenance.push(source(
                &region.source_name,
                "section_start_face",
                SweptElement::Face(start),
            ));
            provenance.push(source(
                &region.source_name,
                "section_end_face",
                SweptElement::Face(end),
            ));
            faces.extend([start, end]);
        }
        let shell = topology.add_shell(true);
        for face in faces {
            topology.shells[shell.0].add_face(face);
        }
        let solid = topology.add_solid(shell);
        provenance.push(source(
            &region.source_name,
            "result_shell",
            SweptElement::Shell(shell),
        ));
        provenance.push(source(
            &region.source_name,
            "result_solid",
            SweptElement::Solid(solid),
        ));
    }
    let _ = path_start;
    topology
        .validate()
        .map_err(|_| "精确扫掠结果拓扑引用无效")?;
    Ok(ExactSweepResult {
        topology,
        provenance,
    })
}

/// 兼容旧参数列表的精确区域扫掠函数签名。
pub type SweepExactRegionsFn = fn(
    &[ExactProfileRegion],
    XYZ<f32>,
    XYZ<f32>,
    XYZ<f32>,
    &str,
    CurveGeometry,
    (f32, f32),
    bool,
    f32,
    f32,
    f32,
) -> Result<ExactSweepResult, &'static str>;

/// 兼容旧调用形式的精确区域扫掠入口。
pub const SWEEP_EXACT_REGIONS: SweepExactRegionsFn =
    |regions,
     profile_origin,
     profile_u,
     profile_v,
     path_source,
     path,
     path_range,
     path_closed,
     twist_radians,
     end_scale,
     tolerance| {
        sweep_exact_regions_request(ExactSweepRequest {
            regions,
            profile_origin,
            profile_u,
            profile_v,
            path_source,
            path,
            path_range,
            path_closed,
            initial_rotation_radians: 0.0,
            twist_radians,
            end_scale,
            tolerance,
        })
    };
pub use SWEEP_EXACT_REGIONS as sweep_exact_regions;

/// 兼容旧参数列表并支持初始旋转的精确扫掠函数签名。
pub type SweepExactRegionsWithInitialRotationFn = fn(
    &[ExactProfileRegion],
    XYZ<f32>,
    XYZ<f32>,
    XYZ<f32>,
    &str,
    CurveGeometry,
    (f32, f32),
    bool,
    f32,
    f32,
    f32,
    f32,
) -> Result<ExactSweepResult, &'static str>;

/// 兼容旧调用形式并支持初始旋转的精确区域扫掠入口。
pub const SWEEP_EXACT_REGIONS_WITH_INITIAL_ROTATION: SweepExactRegionsWithInitialRotationFn =
    |regions,
     profile_origin,
     profile_u,
     profile_v,
     path_source,
     path,
     path_range,
     path_closed,
     initial_rotation_radians,
     twist_radians,
     end_scale,
     tolerance| {
        sweep_exact_regions_request(ExactSweepRequest {
            regions,
            profile_origin,
            profile_u,
            profile_v,
            path_source,
            path,
            path_range,
            path_closed,
            initial_rotation_radians,
            twist_radians,
            end_scale,
            tolerance,
        })
    };
pub use SWEEP_EXACT_REGIONS_WITH_INITIAL_ROTATION as sweep_exact_regions_with_initial_rotation;

struct BuiltLoop {
    start_loop: rcmg_topo::LoopId,
    end_loop: rcmg_topo::LoopId,
    side_faces: Vec<FaceId>,
}

struct SweepLoopBuildRequest<'a> {
    profile: &'a ExactProfileLoop,
    is_outer: bool,
    center: XYZ<f32>,
    u: XYZ<f32>,
    v: XYZ<f32>,
    law: &'a SweepLaw,
    path_source: &'a str,
    closed: bool,
    tolerance: f32,
}

fn build_loop(
    topology: &mut BRepTopology,
    request: SweepLoopBuildRequest<'_>,
    provenance: &mut Vec<SweptProvenance>,
) -> Result<BuiltLoop, &'static str> {
    let SweepLoopBuildRequest {
        profile,
        is_outer,
        center,
        u,
        v,
        law,
        path_source,
        closed,
        tolerance,
    } = request;
    let count = profile.edges.len();
    if count < 2 {
        return Err("精确扫掠轮廓边数不足");
    }
    for index in 0..count {
        if (profile.edges[index].end - profile.edges[(index + 1) % count].start).length()
            > tolerance
        {
            return Err("精确扫掠轮廓不连续");
        }
    }
    let local_edges = profile
        .edges
        .iter()
        .map(|edge| local_edge(edge, center, u, v))
        .collect::<Result<Vec<_>, _>>()?;
    let start_frame = rcmg_topo::evaluate_sweep_frame(law, law.path_parameter_range.0);
    let end_frame = rcmg_topo::evaluate_sweep_frame(law, law.path_parameter_range.1);
    let start_vertices = local_edges
        .iter()
        .map(|edge| topology.add_vertex(place(start_frame, edge.start)))
        .collect::<Vec<_>>();
    let end_vertices = if closed {
        start_vertices.clone()
    } else {
        local_edges
            .iter()
            .map(|edge| topology.add_vertex(place(end_frame, edge.start)))
            .collect()
    };
    let mut start_edges = Vec::new();
    let mut end_edges = Vec::new();
    let mut rails = Vec::new();
    for index in 0..count {
        let next = (index + 1) % count;
        let item = &local_edges[index];
        let start = topology.add_edge(
            start_vertices[index],
            start_vertices[next],
            place_curve(&item.curve, start_frame),
            item.parameter_range,
        );
        start_edges.push(start);
        provenance.push(source(
            &item.source_name,
            "section_start_edge",
            SweptElement::Edge(start),
        ));
        let end = if closed {
            start
        } else {
            topology.add_edge(
                end_vertices[index],
                end_vertices[next],
                place_curve(&item.curve, end_frame),
                item.parameter_range,
            )
        };
        end_edges.push(end);
        if !closed {
            provenance.push(source(
                &item.source_name,
                "section_end_edge",
                SweptElement::Edge(end),
            ));
        }
        let rail = topology.add_edge(
            start_vertices[index],
            end_vertices[index],
            CurveGeometry::SweepRail {
                law: Box::new(law.clone()),
                profile_offset: item.start,
            },
            law.path_parameter_range,
        );
        rails.push(rail);
        provenance.push(source(
            &format!("{}@start|path:{path_source}", item.source_name),
            "sweep_rail",
            SweptElement::Edge(rail),
        ));
    }
    let start_loop = topology.add_loop(is_outer);
    let end_loop = topology.add_loop(is_outer);
    for edge in start_edges.iter().rev() {
        topology.loops[start_loop.0].add_edge(OrientedEdge::reversed(*edge));
    }
    for edge in &end_edges {
        topology.loops[end_loop.0].add_edge(OrientedEdge::forward(*edge));
    }
    let mut side_faces = Vec::new();
    for index in 0..count {
        let next = (index + 1) % count;
        let item = &local_edges[index];
        let side_loop = topology.add_loop(true);
        for edge in [
            OrientedEdge::forward(start_edges[index]),
            OrientedEdge::forward(rails[next]),
            OrientedEdge::reversed(end_edges[index]),
            OrientedEdge::reversed(rails[index]),
        ] {
            topology.loops[side_loop.0].add_edge(edge);
        }
        let face = topology.add_face(
            SurfaceGeometry::CurveSweep {
                profile: item.curve.clone(),
                profile_parameter_range: item.parameter_range,
                law: law.clone(),
            },
            side_loop,
        );
        crate::populate_rectangular_face_pcurves(
            topology,
            face,
            side_loop,
            [
                [item.parameter_range.0, law.path_parameter_range.0],
                [item.parameter_range.1, law.path_parameter_range.0],
                [item.parameter_range.1, law.path_parameter_range.1],
                [item.parameter_range.0, law.path_parameter_range.1],
            ],
        )
        .map_err(|_| "精确扫掠侧面 p-curve 生成失败")?;
        if !is_outer {
            topology.faces[face.0].reverse_orientation();
        }
        side_faces.push(face);
        provenance.push(source(
            &item.source_name,
            "swept_face",
            SweptElement::Face(face),
        ));
    }
    Ok(BuiltLoop {
        start_loop,
        end_loop,
        side_faces,
    })
}

fn local_edge(
    edge: &ExactProfileEdge,
    center: XYZ<f32>,
    u: XYZ<f32>,
    v: XYZ<f32>,
) -> Result<ExactProfileEdge, &'static str> {
    Ok(ExactProfileEdge {
        source_name: edge.source_name.clone(),
        start: local_point(edge.start, center, u, v),
        end: local_point(edge.end, center, u, v),
        curve: local_curve(&edge.curve, center, u, v)?,
        parameter_range: edge.parameter_range,
    })
}
fn local_curve(
    curve: &CurveGeometry,
    center: XYZ<f32>,
    u: XYZ<f32>,
    v: XYZ<f32>,
) -> Result<CurveGeometry, &'static str> {
    Ok(match curve {
        CurveGeometry::Nurbs(value) => {
            CurveGeometry::Nurbs(value.transformed(|point| local_point(point, center, u, v)))
        }
        CurveGeometry::Line { start, end } => CurveGeometry::Line {
            start: local_point(*start, center, u, v),
            end: local_point(*end, center, u, v),
        },
        CurveGeometry::Arc {
            center: origin,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::Arc {
            center: local_point(*origin, center, u, v),
            radius: *radius,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::CircularArc {
            center: origin,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: local_point(*origin, center, u, v),
            normal: local_vector(*normal, u, v),
            reference_direction: local_vector(*reference_direction, u, v),
            radius: *radius,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::SweepRail { .. } | CurveGeometry::LoftRail { .. } => {
            return Err("扫掠截面不能引用程序化轨迹边");
        }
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
            profile_offset: *profile_offset,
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
fn validate(
    regions: &[ExactProfileRegion],
    range: (f32, f32),
    twist: f32,
    scale: f32,
    tolerance: f32,
) -> Result<(), &'static str> {
    if regions.is_empty() {
        Err("精确扫掠至少需要一个区域")
    } else if !range.0.is_finite() || !range.1.is_finite() || (range.1 - range.0).abs() <= tolerance
    {
        Err("精确扫掠路径参数域无效")
    } else if !twist.is_finite() {
        Err("精确扫掠扭转角无效")
    } else if !scale.is_finite() || scale <= 0.0 {
        Err("精确扫掠终点比例无效")
    } else {
        Ok(())
    }
}
fn validate_closure(law: &SweepLaw, tolerance: f32) -> Result<(), &'static str> {
    if (law.end_scale - law.start_scale).abs() > tolerance {
        return Err("闭合路径扫掠要求首尾比例一致");
    }
    let turns = law.twist_radians / TAU;
    if (turns - turns.round()).abs() > 1.0e-5 {
        return Err("闭合路径扫掠扭转必须是整周");
    }
    let a = rcmg_topo::evaluate_sweep_frame(law, law.path_parameter_range.0);
    let b = rcmg_topo::evaluate_sweep_frame(law, law.path_parameter_range.1);
    if (a.origin - b.origin).length() > tolerance || a.x_axis.dot(b.x_axis) < 1.0 - 1.0e-4 {
        return Err("闭合路径扫掠标架首尾不闭合");
    }
    Ok(())
}
fn region_center(region: &ExactProfileRegion, fallback: XYZ<f32>) -> XYZ<f32> {
    if region.outer.edges.is_empty() {
        fallback
    } else {
        region
            .outer
            .edges
            .iter()
            .fold(XYZ::new(0.0, 0.0, 0.0), |sum, edge| sum + edge.start)
            / region.outer.edges.len() as f32
    }
}
fn path_tangent(path: &CurveGeometry, range: (f32, f32), parameter: f32) -> XYZ<f32> {
    let span = range.1 - range.0;
    let h = (span.abs() * 1.0e-4).max(1.0e-5);
    let before = (parameter - h).max(range.0.min(range.1));
    let after = (parameter + h).min(range.0.max(range.1));
    unit(rcmg_topo::evaluate_curve(path, after) - rcmg_topo::evaluate_curve(path, before))
        .unwrap_or(XYZ::new(0.0, 0.0, 1.0))
}
fn plane(frame: SweepFrame) -> SurfaceGeometry {
    SurfaceGeometry::Plane(PlaneSurface::new(frame.origin, frame.x_axis, frame.y_axis))
}
fn local_point(point: XYZ<f32>, center: XYZ<f32>, u: XYZ<f32>, v: XYZ<f32>) -> XYZ<f32> {
    let value = point - center;
    XYZ::new(value.dot(u), value.dot(v), value.dot(u.cross(v)))
}
fn local_vector(value: XYZ<f32>, u: XYZ<f32>, v: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(value.dot(u), value.dot(v), value.dot(u.cross(v)))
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
fn source(name: &str, role: &str, element: SweptElement) -> SweptProvenance {
    SweptProvenance {
        source_name: name.to_string(),
        role: role.to_string(),
        element,
    }
}
fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let size = value.length();
    (size > 1.0e-12).then(|| value / size)
}
