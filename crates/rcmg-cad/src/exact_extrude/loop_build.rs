//! 原外环/孔环拓扑与逐边来源构造；侧壁和pcurve顺序原样保留。
use super::{
    curves::{parameter_line, translate_curve},
    profile_edge::normalized_profile_edge,
    types::*,
};
use crate::exact_edge_direction::CanonicalEdgeDirection;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, FaceOrientation, LoopId, OrientedEdge,
    ParametricCurve2D, SurfaceGeometry,
};
pub(super) struct ExtrudeLoopBuildRequest<'a> {
    pub(super) profile: &'a ExactProfileLoop,
    pub(super) is_outer: bool,
    pub(super) plane_origin: XYZ<f32>,
    pub(super) plane_u: XYZ<f32>,
    pub(super) plane_v: XYZ<f32>,
    pub(super) extrusion: XYZ<f32>,
    pub(super) reverse_extrusion_faces: bool,
    pub(super) tolerance: f32,
}

pub(super) fn build_loop<P: rcmg_mesh::PolygonBoundaryPolicy>(
    topology: &mut BRepTopology,
    request: ExtrudeLoopBuildRequest<'_>,
    provenance: &mut Vec<ExtrudedEdgeProvenance>,
    loop_provenance: &mut Vec<ExtrudedLoopProvenance>,
) -> Result<(LoopId, LoopId), &'static str> {
    let ExtrudeLoopBuildRequest {
        profile,
        is_outer,
        plane_origin,
        plane_u,
        plane_v,
        extrusion,
        reverse_extrusion_faces,
        tolerance,
    } = request;
    if profile.edges.len() < 2 {
        return Err("精确拉伸轮廓边数不足");
    }
    let edges = profile
        .edges
        .iter()
        .map(|edge| normalized_profile_edge(edge, tolerance))
        .collect::<Result<Vec<_>, _>>()?;
    let edges = crate::exact_profile_orientation::canonical_edges_with_boundary::<P>(
        edges,
        is_outer,
        plane_origin,
        plane_u,
        plane_v,
        tolerance,
    )?;
    for index in 0..edges.len() {
        let current = &edges[index];
        let next = &edges[(index + 1) % edges.len()];
        if (current.end - next.start).length() > tolerance {
            return Err("精确拉伸轮廓边未首尾连续");
        }
        crate::exact_planar_pcurve::certify_parameter_range::<P>(
            &current.curve,
            current.parameter_range,
            tolerance,
        )
        .map_err(|_| "精确轮廓参数范围无效")?;
    }
    let periodic = super::periodic::certify(&edges);
    let base_vertices = edges
        .iter()
        .map(|edge| topology.add_vertex(edge.start))
        .collect::<Vec<_>>();
    let top_vertices = edges
        .iter()
        .map(|edge| topology.add_vertex(edge.start + extrusion))
        .collect::<Vec<_>>();
    let mut base_edges = Vec::new();
    let mut top_edges = Vec::new();
    let mut vertical_edges = Vec::new();
    let mut edge_directions = Vec::new();
    for index in 0..edges.len() {
        let next = (index + 1) % edges.len();
        let source = &edges[index];
        let base_direction = CanonicalEdgeDirection::from_profile(
            base_vertices[index],
            base_vertices[next],
            source.parameter_range,
        );
        let top_direction = CanonicalEdgeDirection::from_profile(
            top_vertices[index],
            top_vertices[next],
            source.parameter_range,
        );
        base_edges.push(topology.add_edge(
            base_direction.start_vertex,
            base_direction.end_vertex,
            source.curve.clone(),
            base_direction.parameter_range,
        ));
        top_edges.push(topology.add_edge(
            top_direction.start_vertex,
            top_direction.end_vertex,
            translate_curve(&source.curve, extrusion),
            top_direction.parameter_range,
        ));
        vertical_edges.push(if periodic.is_none() || index == 0 {
            Some(topology.add_edge(
                base_vertices[index],
                top_vertices[index],
                CurveGeometry::Line {
                    start: source.start,
                    end: source.start + extrusion,
                },
                (0., 1.),
            ))
        } else {
            None
        });
        edge_directions.push(base_direction);
    }
    let base_loop = topology.add_loop(is_outer);
    let top_loop = topology.add_loop(is_outer);
    for (edge, direction) in base_edges.iter().zip(&edge_directions) {
        topology.loops[base_loop.0].add_edge(direction.along_profile(*edge));
    }
    for (edge, direction) in top_edges.iter().zip(&edge_directions) {
        topology.loops[top_loop.0].add_edge(direction.along_profile(*edge));
    }
    let mut sides = Vec::with_capacity(edges.len());
    if let Some(circle) = periodic {
        let seam = vertical_edges[0].ok_or("周期侧面缺少真实接缝边")?;
        let side = super::periodic::build(
            topology,
            circle,
            super::periodic::Sections {
                base: &base_edges,
                top: &top_edges,
                directions: &edge_directions,
            },
            seam,
            extrusion,
            reverse_extrusion_faces,
        )?;
        sides.resize(edges.len(), side);
    } else {
        for index in 0..edges.len() {
            let next = (index + 1) % edges.len();
            let direction = &edge_directions[index];
            let vertical_start = vertical_edges[index].ok_or("非周期侧面缺少起点纵边")?;
            let vertical_end = vertical_edges[next].ok_or("非周期侧面缺少终点纵边")?;
            let side_loop = topology.add_loop(true);
            for edge in [
                direction.along_profile(base_edges[index]),
                OrientedEdge::forward(vertical_end),
                direction.against_profile(top_edges[index]),
                OrientedEdge::reversed(vertical_start),
            ] {
                topology.loops[side_loop.0].add_edge(edge);
            }
            let side_face = topology.add_face(
                SurfaceGeometry::CurveExtrusion {
                    profile: edges[index].curve.clone(),
                    direction: extrusion,
                },
                side_loop,
            );
            if reverse_extrusion_faces {
                topology.faces[side_face.0].orientation = FaceOrientation::Reversed;
            }
            let range = direction.parameter_range;
            let profile_start_parameter = edges[index].parameter_range.0;
            let profile_end_parameter = edges[index].parameter_range.1;
            for (edge_index, edge_id, curve, parameter_range) in [
                (
                    0,
                    base_edges[index],
                    parameter_line([range.0, 0.0], [range.1, 0.0], range),
                    range,
                ),
                (
                    1,
                    vertical_end,
                    ParametricCurve2D::Line {
                        origin: [profile_end_parameter, 0.0],
                        direction: [0.0, 1.0],
                    },
                    (0.0, 1.0),
                ),
                (
                    2,
                    top_edges[index],
                    parameter_line([range.0, 1.0], [range.1, 1.0], range),
                    range,
                ),
                (
                    3,
                    vertical_start,
                    ParametricCurve2D::Line {
                        origin: [profile_start_parameter, 0.0],
                        direction: [0.0, 1.0],
                    },
                    (0.0, 1.0),
                ),
            ] {
                topology.add_pcurve(BRepPCurve {
                    face_id: side_face,
                    loop_id: side_loop,
                    edge_index,
                    edge_id,
                    curve,
                    parameter_range,
                });
            }
            sides.push((side_loop, side_face));
        }
    }
    for index in 0..edges.len() {
        let (side_loop, side_face) = sides[index];
        provenance.push(ExtrudedEdgeProvenance {
            source_name: edges[index].source_name.clone(),
            base_start_vertex: base_vertices[index],
            top_start_vertex: top_vertices[index],
            base_edge: base_edges[index],
            top_edge: top_edges[index],
            vertical_start_edge: vertical_edges[index],
            side_loop,
            side_face,
        });
    }
    loop_provenance.push(ExtrudedLoopProvenance {
        source_name: profile.source_name.clone(),
        base_loop,
        top_loop,
    });
    Ok((base_loop, top_loop))
}
