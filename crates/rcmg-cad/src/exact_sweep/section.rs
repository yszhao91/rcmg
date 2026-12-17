//! 有向截面边、轨迹、侧壁和封口环的拓扑装配。
use super::{
    placement::{local_edge, place, place_curve},
    *,
};
use crate::ExactProfileLoop;
use alloc::format;
use rcmg_topo::OrientedEdge;
pub(super) struct BuiltLoop {
    pub(super) start_loop: rcmg_topo::LoopId,
    pub(super) end_loop: rcmg_topo::LoopId,
    pub(super) side_faces: Vec<FaceId>,
}

pub(super) struct SweepLoopBuildRequest<'a> {
    pub(super) profile: &'a ExactProfileLoop,
    pub(super) is_outer: bool,
    pub(super) center: XYZ<f32>,
    pub(super) u: XYZ<f32>,
    pub(super) v: XYZ<f32>,
    pub(super) law: &'a SweepLaw,
    pub(super) path_source: &'a str,
    pub(super) closed: bool,
    pub(super) tolerance: f32,
}

pub(super) fn build_loop(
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
    // 两端均沿截面有向环建边。起点端面的 Reversed 已承担外向翻转。
    for edge in &start_edges {
        topology.loops[start_loop.0].add_edge(OrientedEdge::forward(*edge));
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
        // 截面合同要求孔环顺时针，侧壁参数方向已指向孔内，再翻面会破坏共边方向。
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
