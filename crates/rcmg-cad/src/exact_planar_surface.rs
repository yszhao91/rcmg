//! 带孔精确平面填充曲面的开放 B-Rep 构造。

extern crate alloc;

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{BRepTopology, EdgeId, FaceId, ShellId, SurfaceGeometry};

use crate::{ExactProfileLoop, ExactProfileRegion, exact_edge_direction::CanonicalEdgeDirection};

/// 平面填充产生的稳定拓扑元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarSurfaceElement {
    #[doc = "边子形状或结果元素。"]
    Edge(EdgeId),
    #[doc = "面子形状或结果元素。"]
    Face(FaceId),
    #[doc = "壳子形状、抽壳特征或结果元素。"]
    Shell(ShellId),
}

/// 平面填充拓扑来源记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanarSurfaceProvenance {
    /// 来源输入的稳定名称。
    pub source_name: String,
    /// 元素在操作结果中的语义角色。
    pub role: String,
    /// 来源记录所指向的结果元素。
    pub element: PlanarSurfaceElement,
}

/// 一个或多个平面开放壳。
#[derive(Debug, Clone)]
pub struct ExactPlanarSurfaceResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 结果拓扑的稳定来源记录。
    pub provenance: Vec<PlanarSurfaceProvenance>,
}

/// 从同一草图平面上的精确区域构造带孔平面面片。
pub fn fill_exact_planar_regions(
    regions: &[ExactProfileRegion],
    plane_origin: XYZ<f32>,
    plane_u: XYZ<f32>,
    plane_v: XYZ<f32>,
    tolerance: f32,
) -> Result<ExactPlanarSurfaceResult, &'static str> {
    if regions.is_empty() {
        return Err("平面填充至少需要一个区域");
    }
    if !finite(plane_origin) || !tolerance.is_finite() || tolerance <= 0.0 {
        return Err("平面填充原点或容差无效");
    }
    let u = unit(plane_u).ok_or("平面填充 U 轴退化")?;
    let normal = unit(u.cross(plane_v)).ok_or("平面填充法向退化")?;
    let v = normal.cross(u);
    let mut topology = BRepTopology::new();
    let mut provenance = Vec::new();
    for region in regions {
        let outer = build_loop(
            &mut topology,
            &region.outer,
            true,
            plane_origin,
            normal,
            tolerance,
            &mut provenance,
        )?;
        let holes = region
            .holes
            .iter()
            .map(|hole| {
                build_loop(
                    &mut topology,
                    hole,
                    false,
                    plane_origin,
                    normal,
                    tolerance,
                    &mut provenance,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let face = topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(plane_origin, u, v)),
            outer,
        );
        for hole in holes {
            topology.faces[face.0].add_inner_loop(hole);
        }
        crate::populate_planar_face_pcurves(&mut topology, face, plane_origin, u, v, tolerance)
            .map_err(|_| "平面填充 p-curve 生成失败")?;
        let shell = topology.add_shell(false);
        topology.shells[shell.0].add_face(face);
        provenance.push(source(
            &region.source_name,
            "filled_face",
            PlanarSurfaceElement::Face(face),
        ));
        provenance.push(source(
            &region.source_name,
            "result_open_shell",
            PlanarSurfaceElement::Shell(shell),
        ));
    }
    topology.validate().map_err(|_| "平面填充拓扑引用无效")?;
    Ok(ExactPlanarSurfaceResult {
        topology,
        provenance,
    })
}

fn build_loop(
    topology: &mut BRepTopology,
    profile: &ExactProfileLoop,
    outer: bool,
    plane_origin: XYZ<f32>,
    normal: XYZ<f32>,
    tolerance: f32,
    provenance: &mut Vec<PlanarSurfaceProvenance>,
) -> Result<rcmg_topo::LoopId, &'static str> {
    if profile.edges.is_empty() {
        return Err("平面填充边界环为空");
    }
    for index in 0..profile.edges.len() {
        let edge = &profile.edges[index];
        let next = &profile.edges[(index + 1) % profile.edges.len()];
        if (edge.end - next.start).length() > tolerance {
            return Err("平面填充边界环不连续");
        }
        for point in [edge.start, edge.end] {
            if !finite(point) || (point - plane_origin).dot(normal).abs() > tolerance {
                return Err("平面填充边界不在目标平面内");
            }
        }
    }
    let vertices = profile
        .edges
        .iter()
        .map(|edge| topology.add_vertex(edge.start))
        .collect::<Vec<_>>();
    let loop_id = topology.add_loop(outer);
    for (index, profile_edge) in profile.edges.iter().enumerate() {
        let next = (index + 1) % vertices.len();
        // 与Extrude共用唯一native方向适配：逆行仅改变LoopUse，
        // 不反造Curve支撑，不把递减trim写成非法BRepEdge/pcurve参数域。
        let direction = CanonicalEdgeDirection::from_profile(
            vertices[index],
            vertices[next],
            profile_edge.parameter_range,
        );
        let edge = topology.add_edge(
            direction.start_vertex,
            direction.end_vertex,
            profile_edge.curve.clone(),
            direction.parameter_range,
        );
        topology.loops[loop_id.0].add_edge(direction.along_profile(edge));
        provenance.push(source(
            &profile_edge.source_name,
            "boundary_edge",
            PlanarSurfaceElement::Edge(edge),
        ));
    }
    Ok(loop_id)
}

fn source(name: &str, role: &str, element: PlanarSurfaceElement) -> PlanarSurfaceProvenance {
    PlanarSurfaceProvenance {
        source_name: name.to_string(),
        role: role.to_string(),
        element,
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length > 1.0e-12).then(|| value / length)
}

#[cfg(test)]
mod direction_tests;
