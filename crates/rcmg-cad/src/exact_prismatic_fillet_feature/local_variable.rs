//! 变半径直棱柱圆角的局部拓扑修剪。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, LoftEndCondition, OrientedEdge, SurfaceGeometry,
};

use crate::{
    ExactFeatureError, ExactFeatureKernelResult, ExactResolvedSubshape, ExactSubshapeEvolution,
    ExactSubshapeReference,
};

use super::local::{
    LocalFilletChange, add_end_arc, add_line, end_neighborhood, insert_end_arc,
    opposite_face_orientation, replace_face_edge, retarget_line_edge, rewrite_line,
};
use super::variable::intermediate_section;
use super::{FilletGeometry, adjacent_faces, kernel, refresh_pcurves};

struct VariableSection {
    source: XYZ<f32>,
    first_point: XYZ<f32>,
    second_point: XYZ<f32>,
    radius: f32,
}

struct SectionGeometry {
    curves: Vec<CurveGeometry>,
    ranges: Vec<(f32, f32)>,
}

/// 对每条互不干涉的选择边按各自二面角执行同一变半径律。
pub(super) fn execute_variable_fillet(
    input: &BRepTopology,
    deleted: &[ExactSubshapeReference],
    selected: &[EdgeId],
    geometries: &[FilletGeometry],
    stations: &[(f32, f32)],
    tolerance: f32,
) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
    let mut topology = input.clone();
    let mut affected_faces = Vec::new();
    let mut generated = Vec::new();
    for (edge_id, geometry) in selected.iter().copied().zip(geometries) {
        let change =
            apply_local_variable_fillet(&mut topology, edge_id, geometry, stations, tolerance)?;
        affected_faces.extend(change.affected_faces);
        generated.extend(change.generated);
    }
    affected_faces.sort_by_key(|face| face.0);
    affected_faces.dedup();
    let modified = affected_faces
        .into_iter()
        .map(|face| {
            Ok(ExactSubshapeEvolution {
                source: ExactSubshapeReference::face(input, face, tolerance)
                    .map_err(ExactFeatureError::Selection)?,
                results: vec![
                    ExactSubshapeReference::face(&topology, face, tolerance)
                        .map_err(ExactFeatureError::Selection)?,
                ],
            })
        })
        .collect::<Result<Vec<_>, ExactFeatureError>>()?;
    Ok(ExactFeatureKernelResult {
        topology,
        modified,
        generated,
        deleted: deleted.to_vec(),
        diagnostics: Vec::new(),
        audit: None,
    })
}

fn apply_local_variable_fillet(
    topology: &mut BRepTopology,
    edge_id: EdgeId,
    geometry: &FilletGeometry,
    stations: &[(f32, f32)],
    tolerance: f32,
) -> Result<LocalFilletChange, ExactFeatureError> {
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(ExactFeatureError::InvalidInput)?
        .clone();
    let side_faces = adjacent_faces(topology, edge_id);
    if side_faces.len() != 2 {
        return Err(kernel("FILLET_NON_MANIFOLD", "圆角边必须恰好邻接两张面"));
    }
    let start = end_neighborhood(
        topology,
        edge_id,
        &side_faces,
        edge.start_vertex,
        geometry.axis,
        tolerance,
    )?;
    let end = end_neighborhood(
        topology,
        edge_id,
        &side_faces,
        edge.end_vertex,
        geometry.axis,
        tolerance,
    )?;
    let scale = 1.0 / (geometry.interior_angle * 0.5).tan();
    let sections = stations
        .iter()
        .map(|(parameter, radius)| {
            let source =
                geometry.source_start + (geometry.source_end - geometry.source_start) * *parameter;
            let distance = radius * scale;
            VariableSection {
                source,
                first_point: source + geometry.first_inward * distance,
                second_point: source + geometry.second_inward * distance,
                radius: *radius,
            }
        })
        .collect::<Vec<_>>();
    let first = sections.first().ok_or(ExactFeatureError::InvalidInput)?;
    let last = sections.last().ok_or(ExactFeatureError::InvalidInput)?;
    topology.vertices[edge.start_vertex.0].point = first.first_point;
    topology.vertices[edge.end_vertex.0].point = last.first_point;
    let start_vertices = [edge.start_vertex, topology.add_vertex(first.second_point)];
    let end_vertices = [edge.end_vertex, topology.add_vertex(last.second_point)];
    for side_index in 0..2 {
        retarget_line_edge(
            topology,
            start.boundary_edges[side_index],
            edge.start_vertex,
            start_vertices[side_index],
        )?;
        retarget_line_edge(
            topology,
            end.boundary_edges[side_index],
            edge.end_vertex,
            end_vertices[side_index],
        )?;
    }
    rewrite_line(topology, edge_id, start_vertices[0], end_vertices[0]);
    let first_rail = edge_id;
    let second_rail = add_line(topology, start_vertices[1], end_vertices[1]);
    set_loft_rail(
        topology,
        first_rail,
        sections.iter().map(|section| section.first_point).collect(),
    );
    set_loft_rail(
        topology,
        second_rail,
        sections
            .iter()
            .map(|section| section.second_point)
            .collect(),
    );
    let start_arc = add_end_arc(
        topology,
        start.face,
        geometry,
        first.radius,
        start_vertices[1],
        start_vertices[0],
        tolerance,
    )?;
    let end_arc = add_end_arc(
        topology,
        end.face,
        geometry,
        last.radius,
        end_vertices[0],
        end_vertices[1],
        tolerance,
    )?;
    replace_face_edge(topology, side_faces[0], edge_id, first_rail)?;
    replace_face_edge(topology, side_faces[1], edge_id, second_rail)?;
    insert_end_arc(topology, start.face, start.boundary_edges, start_arc)?;
    insert_end_arc(topology, end.face, end.boundary_edges, end_arc)?;

    let section_geometry =
        section_geometry(topology, geometry, &sections, start_arc, end_arc, tolerance)?;
    let blend_loop = topology.add_loop(true);
    topology.loops[blend_loop.0].edges = vec![
        OrientedEdge::forward(first_rail),
        OrientedEdge::forward(end_arc),
        OrientedEdge::reversed(second_rail),
        OrientedEdge::forward(start_arc),
    ];
    let blend_face = topology.add_face(
        SurfaceGeometry::CurveLoft {
            sections: section_geometry.curves,
            section_parameter_ranges: section_geometry.ranges,
            section_parameters: stations.iter().map(|station| station.0).collect(),
            closed: false,
            ruled: true,
            start_condition: LoftEndCondition::default(),
            end_condition: LoftEndCondition::default(),
        },
        blend_loop,
    );
    topology.faces[blend_face.0].orientation =
        opposite_face_orientation(topology, side_faces[0], first_rail)?;
    let shells = topology
        .shells
        .iter_mut()
        .filter(|shell| side_faces.iter().all(|face| shell.faces.contains(face)))
        .collect::<Vec<_>>();
    if shells.len() != 1 {
        return Err(kernel(
            "FILLET_SHELL_TOPOLOGY",
            "圆角局部相邻面必须同属唯一实体外壳",
        ));
    }
    shells
        .into_iter()
        .next()
        .expect("长度已验证")
        .add_face(blend_face);

    let mut changed_edges = vec![
        start.boundary_edges[0],
        start.boundary_edges[1],
        end.boundary_edges[0],
        end.boundary_edges[1],
        first_rail,
        second_rail,
        start_arc,
        end_arc,
    ];
    changed_edges.sort_by_key(|edge| edge.0);
    changed_edges.dedup();
    refresh_pcurves(topology, blend_face, &changed_edges, tolerance)?;
    let generated = core::iter::once(ExactResolvedSubshape::Face(blend_face))
        .chain(
            [first_rail, second_rail, start_arc, end_arc]
                .into_iter()
                .map(ExactResolvedSubshape::Edge),
        )
        .map(|shape| match shape {
            ExactResolvedSubshape::Face(face) => {
                ExactSubshapeReference::face(topology, face, tolerance)
            }
            ExactResolvedSubshape::Edge(edge) => {
                ExactSubshapeReference::edge(topology, edge, tolerance)
            }
            ExactResolvedSubshape::Vertex(_) => unreachable!(),
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(ExactFeatureError::Selection)?;
    Ok(LocalFilletChange {
        affected_faces: vec![side_faces[0], side_faces[1], start.face, end.face],
        generated,
    })
}

fn section_geometry(
    topology: &BRepTopology,
    geometry: &FilletGeometry,
    stations: &[VariableSection],
    start_arc: EdgeId,
    end_arc: EdgeId,
    tolerance: f32,
) -> Result<SectionGeometry, ExactFeatureError> {
    let mut curves = Vec::with_capacity(stations.len());
    let mut ranges = Vec::with_capacity(stations.len());
    for (index, section) in stations.iter().enumerate() {
        let section = if index == 0 {
            let edge = &topology.edges[start_arc.0];
            (edge.curve.clone(), edge.parameter_range)
        } else if index + 1 == stations.len() {
            let edge = &topology.edges[end_arc.0];
            (edge.curve.clone(), edge.parameter_range)
        } else {
            intermediate_section(
                geometry,
                section.source,
                section.radius,
                section.first_point,
                section.second_point,
                tolerance,
            )?
        };
        curves.push(section.0);
        ranges.push(section.1);
    }
    Ok(SectionGeometry { curves, ranges })
}

fn set_loft_rail(topology: &mut BRepTopology, edge_id: EdgeId, points: Vec<XYZ<f32>>) {
    topology.edges[edge_id.0].curve = CurveGeometry::LoftRail {
        section_points: points,
        closed: false,
        smooth: false,
    };
    topology.edges[edge_id.0].parameter_range = (0.0, 1.0);
}
