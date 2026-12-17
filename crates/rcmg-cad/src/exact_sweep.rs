//! 精确截面区域沿程序化路径规律生成 B-Rep 实体。

extern crate alloc;
mod placement;
mod space;
pub use space::{ExactPolylineSweepRequest, SweepCorner, sweep_exact_polyline};
mod section;
use crate::ExactProfileRegion;
use alloc::{
    boxed::Box,
    string::{String, ToString},
    vec::Vec,
};
use core::f32::consts::TAU;
use placement::region_center;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, FaceId, FaceOrientation, ShellId, SurfaceGeometry,
    SweepFrame, SweepLaw,
};
use section::{SweepLoopBuildRequest, build_loop};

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

mod compat;
pub use compat::*;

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
