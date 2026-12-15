//! 拓扑一致精确区域序列的程序化 B-Rep 放样。

extern crate alloc;
mod alignment;
mod loop_build;
use crate::ExactProfileRegion;
use alignment::{align_sections, validate_connectors};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use loop_build::{LoftLoopBuildOptions, build_loop};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, EdgeId, FaceId, FaceOrientation, LoftEndCondition, ShellId, SurfaceGeometry,
};

/// 带截面平面的精确放样截面。
#[derive(Debug, Clone)]
pub struct ExactLoftSection {
    /// 稳定来源名。
    pub source_name: String,
    /// 精确区域。
    pub region: ExactProfileRegion,
    /// 平面原点。
    pub plane_origin: XYZ<f32>,
    /// 平面 U 轴。
    pub plane_u: XYZ<f32>,
    /// 平面 V 轴。
    pub plane_v: XYZ<f32>,
}
/// 由每个截面上的稳定来源边定义的放样连接器。
#[derive(Debug, Clone)]
pub struct ExactLoftConnector {
    /// 连接器稳定 ID。
    pub id: String,
    /// 0 为外环，1.. 为孔环。
    pub loop_index: usize,
    /// 与截面序列一一对应的来源边名。
    pub source_names: Vec<String>,
}
/// 放样生成元素。
#[derive(Debug, Clone, Copy)]
pub enum LoftedElement {
    /// 边。
    Edge(EdgeId),
    /// 面。
    Face(FaceId),
    /// 壳。
    Shell(ShellId),
    /// 实体。
    Solid(usize),
}
/// 放样来源映射。
#[derive(Debug, Clone)]
pub struct LoftedProvenance {
    /// 来源名。
    pub source_name: String,
    /// 角色。
    pub role: String,
    /// 元素。
    pub element: LoftedElement,
}
/// 精确放样结果。
#[derive(Debug, Clone)]
pub struct ExactLoftResult {
    /// 权威拓扑。
    pub topology: BRepTopology,
    /// 来源映射。
    pub provenance: Vec<LoftedProvenance>,
}

/// 对拓扑一致的截面序列建立开放或周期闭合放样实体。
pub fn loft_exact_sections(
    sections: &[ExactLoftSection],
    connectors: &[ExactLoftConnector],
    start_condition: LoftEndCondition,
    end_condition: LoftEndCondition,
    closed: bool,
    ruled: bool,
    tolerance: f32,
) -> Result<ExactLoftResult, &'static str> {
    let minimum = if closed { 3 } else { 2 };
    if sections.len() < minimum {
        return Err("精确放样截面数量不足");
    }
    let hole_count = sections[0].region.holes.len();
    if sections
        .iter()
        .any(|section| section.region.holes.len() != hole_count)
    {
        return Err("精确放样孔洞数量不一致");
    }
    validate_connectors(connectors, sections.len(), hole_count)?;
    let mut aligned = sections.to_vec();
    align_sections(&mut aligned, connectors)?;
    let mut topology = BRepTopology::new();
    let mut provenance = Vec::new();
    let mut built = Vec::new();
    let loop_options = LoftLoopBuildOptions {
        start_condition,
        end_condition,
        closed,
        ruled,
        tolerance,
    };
    built.push(build_loop(
        &mut topology,
        aligned
            .iter()
            .map(|section| &section.region.outer)
            .collect(),
        true,
        loop_options,
        &mut provenance,
    )?);
    for hole in 0..hole_count {
        built.push(build_loop(
            &mut topology,
            aligned
                .iter()
                .map(|section| &section.region.holes[hole])
                .collect(),
            false,
            loop_options,
            &mut provenance,
        )?);
    }
    let mut faces = built
        .iter()
        .flat_map(|item| item.side_faces.iter().copied())
        .collect::<Vec<_>>();
    if !closed {
        let first = &aligned[0];
        let last = aligned.last().ok_or("精确放样末截面不存在")?;
        let start = topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(
                first.plane_origin,
                first.plane_u,
                first.plane_v,
            )),
            built[0].start_loop,
        );
        let end = topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(
                last.plane_origin,
                last.plane_u,
                last.plane_v,
            )),
            built[0].end_loop,
        );
        topology.faces[start.0].orientation = FaceOrientation::Reversed;
        for item in built.iter().skip(1) {
            topology.faces[start.0].add_inner_loop(item.start_loop);
            topology.faces[end.0].add_inner_loop(item.end_loop);
        }
        crate::populate_planar_face_pcurves(
            &mut topology,
            start,
            first.plane_origin,
            first.plane_u,
            first.plane_v,
            tolerance,
        )
        .map_err(|_| "精确放样起始端 p-curve 生成失败")?;
        crate::populate_planar_face_pcurves(
            &mut topology,
            end,
            last.plane_origin,
            last.plane_u,
            last.plane_v,
            tolerance,
        )
        .map_err(|_| "精确放样结束端 p-curve 生成失败")?;
        provenance.push(source(
            &first.source_name,
            "section_start_face",
            LoftedElement::Face(start),
        ));
        provenance.push(source(
            &last.source_name,
            "section_end_face",
            LoftedElement::Face(end),
        ));
        faces.extend([start, end]);
    }
    let shell = topology.add_shell(true);
    for face in faces {
        topology.shells[shell.0].add_face(face);
    }
    let solid = topology.add_solid(shell);
    let result_source = aligned
        .iter()
        .map(|section| section.source_name.as_str())
        .collect::<Vec<_>>()
        .join("|");
    provenance.push(source(
        &result_source,
        "result_shell",
        LoftedElement::Shell(shell),
    ));
    provenance.push(source(
        &result_source,
        "result_solid",
        LoftedElement::Solid(solid),
    ));
    topology.validate().map_err(|_| "精确放样拓扑引用无效")?;
    Ok(ExactLoftResult {
        topology,
        provenance,
    })
}

fn source(name: &str, role: &str, element: LoftedElement) -> LoftedProvenance {
    LoftedProvenance {
        source_name: name.to_string(),
        role: role.to_string(),
        element,
    }
}
