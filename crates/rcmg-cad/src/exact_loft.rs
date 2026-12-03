//! 拓扑一致精确区域序列的程序化 B-Rep 放样。

extern crate alloc;
use crate::{ExactProfileLoop, ExactProfileRegion};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, FaceId, FaceOrientation, LoftEndCondition, OrientedEdge,
    ShellId, SurfaceGeometry,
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

struct BuiltLoop {
    start_loop: rcmg_topo::LoopId,
    end_loop: rcmg_topo::LoopId,
    side_faces: Vec<FaceId>,
}

#[derive(Debug, Clone, Copy)]
struct LoftLoopBuildOptions {
    start_condition: LoftEndCondition,
    end_condition: LoftEndCondition,
    closed: bool,
    ruled: bool,
    tolerance: f32,
}

fn build_loop(
    topology: &mut BRepTopology,
    loops: Vec<&ExactProfileLoop>,
    is_outer: bool,
    options: LoftLoopBuildOptions,
    provenance: &mut Vec<LoftedProvenance>,
) -> Result<BuiltLoop, &'static str> {
    let LoftLoopBuildOptions {
        start_condition,
        end_condition,
        closed,
        ruled,
        tolerance,
    } = options;
    let count = loops[0].edges.len();
    if count < 2 || loops.iter().any(|item| item.edges.len() != count) {
        return Err("精确放样对应环边数不一致");
    }
    for item in &loops {
        for index in 0..count {
            if (item.edges[index].end - item.edges[(index + 1) % count].start).length() > tolerance
            {
                return Err("精确放样截面环不连续");
            }
        }
    }
    let start_vertices = loops[0]
        .edges
        .iter()
        .map(|edge| topology.add_vertex(edge.start))
        .collect::<Vec<_>>();
    let end_vertices = if closed {
        start_vertices.clone()
    } else {
        loops
            .last()
            .unwrap_or(&loops[0])
            .edges
            .iter()
            .map(|edge| topology.add_vertex(edge.start))
            .collect()
    };
    let mut start_edges = Vec::new();
    let mut end_edges = Vec::new();
    let mut rails = Vec::new();
    for index in 0..count {
        let next = (index + 1) % count;
        let first = &loops[0].edges[index];
        let last = &loops.last().unwrap_or(&loops[0]).edges[index];
        let start = topology.add_edge(
            start_vertices[index],
            start_vertices[next],
            first.curve.clone(),
            first.parameter_range,
        );
        start_edges.push(start);
        provenance.push(source(
            &first.source_name,
            "section_start_edge",
            LoftedElement::Edge(start),
        ));
        let end = if closed {
            start
        } else {
            topology.add_edge(
                end_vertices[index],
                end_vertices[next],
                last.curve.clone(),
                last.parameter_range,
            )
        };
        end_edges.push(end);
        if !closed {
            provenance.push(source(
                &last.source_name,
                "section_end_edge",
                LoftedElement::Edge(end),
            ));
        }
        let points = loops
            .iter()
            .map(|item| item.edges[index].start)
            .collect::<Vec<_>>();
        let rail = topology.add_edge(
            start_vertices[index],
            end_vertices[index],
            CurveGeometry::LoftRail {
                section_points: points,
                closed,
                smooth: !ruled,
            },
            (0.0, 1.0),
        );
        rails.push(rail);
        provenance.push(source(
            &format!("{}@loft_vertex", first.source_name),
            "loft_rail",
            LoftedElement::Edge(rail),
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
        let side_loop = topology.add_loop(true);
        for edge in [
            OrientedEdge::forward(start_edges[index]),
            OrientedEdge::forward(rails[next]),
            OrientedEdge::reversed(end_edges[index]),
            OrientedEdge::reversed(rails[index]),
        ] {
            topology.loops[side_loop.0].add_edge(edge);
        }
        let curves = loops
            .iter()
            .map(|item| item.edges[index].curve.clone())
            .collect();
        let ranges = loops
            .iter()
            .map(|item| item.edges[index].parameter_range)
            .collect();
        let section_parameters = (0..loops.len())
            .map(|section| {
                section as f32
                    / (if closed {
                        loops.len() as f32
                    } else {
                        (loops.len() - 1) as f32
                    })
            })
            .collect();
        let face = topology.add_face(
            SurfaceGeometry::CurveLoft {
                sections: curves,
                section_parameter_ranges: ranges,
                section_parameters,
                start_condition,
                end_condition,
                closed,
                ruled,
            },
            side_loop,
        );
        crate::populate_rectangular_face_pcurves(
            topology,
            face,
            side_loop,
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        )
        .map_err(|_| "精确放样侧面 p-curve 生成失败")?;
        if !is_outer {
            topology.faces[face.0].reverse_orientation();
        }
        side_faces.push(face);
        let names = loops
            .iter()
            .map(|item| item.edges[index].source_name.as_str())
            .collect::<Vec<_>>()
            .join("|");
        provenance.push(source(&names, "lofted_face", LoftedElement::Face(face)));
    }
    Ok(BuiltLoop {
        start_loop,
        end_loop,
        side_faces,
    })
}
fn align_sections(
    sections: &mut [ExactLoftSection],
    connectors: &[ExactLoftConnector],
) -> Result<(), &'static str> {
    for index in 1..sections.len() {
        let (previous_values, current_values) = sections.split_at_mut(index);
        let previous = &previous_values[index - 1];
        let current = &mut current_values[0];
        let outer_shift = connector_shift(
            connectors,
            0,
            index,
            &previous.region.outer,
            &current.region.outer,
        )?;
        align_loop(
            &previous.region.outer,
            &mut current.region.outer,
            outer_shift,
        )?;
        for hole in 0..current.region.holes.len() {
            let previous_loop = &previous.region.holes[hole];
            let shift = connector_shift(
                connectors,
                hole + 1,
                index,
                previous_loop,
                &current.region.holes[hole],
            )?;
            align_loop(previous_loop, &mut current.region.holes[hole], shift)?;
        }
    }
    verify_connectors(sections, connectors)
}
fn align_loop(
    previous: &ExactProfileLoop,
    current: &mut ExactProfileLoop,
    explicit_shift: Option<usize>,
) -> Result<(), &'static str> {
    if previous.edges.len() != current.edges.len() {
        return Err("放样截面边数不一致，需要分段连接器");
    }
    let (a_center, a_scale) = normalization(previous);
    let (b_center, b_scale) = normalization(current);
    let count = current.edges.len();
    let best = explicit_shift.unwrap_or_else(|| {
        (0..count)
            .min_by(|left, right| {
                cost(
                    previous, current, *left, a_center, a_scale, b_center, b_scale,
                )
                .total_cmp(&cost(
                    previous, current, *right, a_center, a_scale, b_center, b_scale,
                ))
            })
            .unwrap_or(0)
    });
    current.edges.rotate_left(best);
    Ok(())
}
fn validate_connectors(
    connectors: &[ExactLoftConnector],
    section_count: usize,
    hole_count: usize,
) -> Result<(), &'static str> {
    let mut ids = Vec::new();
    for connector in connectors {
        if connector.id.trim().is_empty() || ids.contains(&connector.id) {
            return Err("放样连接器 ID 为空或重复");
        }
        ids.push(connector.id.clone());
        if connector.loop_index > hole_count {
            return Err("放样连接器环索引越界");
        }
        if connector.source_names.len() != section_count {
            return Err("放样连接器点数必须等于截面数");
        }
    }
    Ok(())
}
fn connector_shift(
    connectors: &[ExactLoftConnector],
    loop_index: usize,
    section: usize,
    previous: &ExactProfileLoop,
    current: &ExactProfileLoop,
) -> Result<Option<usize>, &'static str> {
    let Some(connector) = connectors.iter().find(|item| item.loop_index == loop_index) else {
        return Ok(None);
    };
    let previous_source = connector
        .source_names
        .get(section - 1)
        .ok_or("放样连接器缺少前一截面来源")?;
    let current_source = connector
        .source_names
        .get(section)
        .ok_or("放样连接器缺少当前截面来源")?;
    let previous_index = previous
        .edges
        .iter()
        .position(|edge| source_matches(&edge.source_name, previous_source))
        .ok_or("放样连接器没有命中前一截面边")?;
    let current_index = current
        .edges
        .iter()
        .position(|edge| source_matches(&edge.source_name, current_source))
        .ok_or("放样连接器没有命中当前截面边")?;
    Ok(Some(
        (current_index + current.edges.len() - previous_index) % current.edges.len(),
    ))
}
fn verify_connectors(
    sections: &[ExactLoftSection],
    connectors: &[ExactLoftConnector],
) -> Result<(), &'static str> {
    for connector in connectors {
        let mut expected = None;
        for (section_index, section) in sections.iter().enumerate() {
            let loop_item = if connector.loop_index == 0 {
                &section.region.outer
            } else {
                &section.region.holes[connector.loop_index - 1]
            };
            let source = &connector.source_names[section_index];
            let index = loop_item
                .edges
                .iter()
                .position(|edge| source_matches(&edge.source_name, source))
                .ok_or("放样连接器来源边失效")?;
            if let Some(value) = expected {
                if value != index {
                    return Err("多个放样连接器的环向顺序不一致");
                }
            } else {
                expected = Some(index);
            }
        }
    }
    Ok(())
}
fn source_matches(exact: &str, requested: &str) -> bool {
    exact == requested
        || exact
            .strip_prefix(requested)
            .is_some_and(|tail| tail.starts_with('@'))
}
fn normalization(value: &ExactProfileLoop) -> (XYZ<f32>, f32) {
    let center = value
        .edges
        .iter()
        .fold(XYZ::new(0.0, 0.0, 0.0), |sum, edge| sum + edge.start)
        / value.edges.len().max(1) as f32;
    let scale = (value
        .edges
        .iter()
        .map(|edge| (edge.start - center).length().powi(2))
        .sum::<f32>()
        / value.edges.len().max(1) as f32)
        .sqrt()
        .max(1.0e-8);
    (center, scale)
}
fn cost(
    a: &ExactProfileLoop,
    b: &ExactProfileLoop,
    shift: usize,
    ac: XYZ<f32>,
    asize: f32,
    bc: XYZ<f32>,
    bsize: f32,
) -> f32 {
    a.edges
        .iter()
        .enumerate()
        .map(|(index, edge)| {
            ((edge.start - ac) / asize
                - (b.edges[(index + shift) % b.edges.len()].start - bc) / bsize)
                .length()
                .powi(2)
        })
        .sum()
}
fn source(name: &str, role: &str, element: LoftedElement) -> LoftedProvenance {
    LoftedProvenance {
        source_name: name.to_string(),
        role: role.to_string(),
        element,
    }
}
