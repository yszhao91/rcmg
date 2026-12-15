//! 截面对应边、轴向轨迹、封盖环和放样侧面。
use super::{LoftedElement, LoftedProvenance, source};
use crate::ExactProfileLoop;
use alloc::{format, vec::Vec};
use rcmg_topo::{
    BRepTopology, CurveGeometry, FaceId, LoftEndCondition, OrientedEdge, SurfaceGeometry,
};
pub(super) struct BuiltLoop {
    pub(super) start_loop: rcmg_topo::LoopId,
    pub(super) end_loop: rcmg_topo::LoopId,
    pub(super) side_faces: Vec<FaceId>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct LoftLoopBuildOptions {
    pub(super) start_condition: LoftEndCondition,
    pub(super) end_condition: LoftEndCondition,
    pub(super) closed: bool,
    pub(super) ruled: bool,
    pub(super) tolerance: f32,
}

pub(super) fn build_loop(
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
    // 起始封盖已经通过 FaceOrientation::Reversed 翻转。环遵循截面参数方向，
    // 再翻一次会让封盖与侧壁沿同一方向使用公共边，导致闭壳不可定向。
    for edge in &start_edges {
        topology.loops[start_loop.0].add_edge(OrientedEdge::forward(*edge));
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
