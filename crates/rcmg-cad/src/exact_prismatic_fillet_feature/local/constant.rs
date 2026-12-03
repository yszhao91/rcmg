//! 原常半径局部TX与曲面装配正文。
use super::*;
pub(in crate::exact_prismatic_fillet_feature) fn execute_constant_fillet(
    input: &BRepTopology,
    deleted: &[ExactSubshapeReference],
    selected: &[EdgeId],
    geometries: &[FilletGeometry],
    radius: f32,
    tangent_distances: &[f32],
    tolerance: f32,
) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
    let mut topology = input.clone();
    let mut affected_faces = Vec::new();
    let mut generated = Vec::new();
    for ((edge_id, geometry), tangent_distance) in selected
        .iter()
        .copied()
        .zip(geometries)
        .zip(tangent_distances)
    {
        let change = apply_local_fillet(
            &mut topology,
            edge_id,
            geometry,
            radius,
            *tangent_distance,
            tolerance,
        )?;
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

fn apply_local_fillet(
    topology: &mut BRepTopology,
    edge_id: EdgeId,
    geometry: &FilletGeometry,
    radius: f32,
    tangent_distance: f32,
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
    let start_points = [
        geometry.source_start + geometry.first_inward * tangent_distance,
        geometry.source_start + geometry.second_inward * tangent_distance,
    ];
    let end_points = [
        geometry.source_end + geometry.first_inward * tangent_distance,
        geometry.source_end + geometry.second_inward * tangent_distance,
    ];
    // 原端点槽位随第一条切向 rail 演化；仅第二侧需要新增端点。
    topology.vertices[edge.start_vertex.0].point = start_points[0];
    topology.vertices[edge.end_vertex.0].point = end_points[0];
    let start_vertices = [edge.start_vertex, topology.add_vertex(start_points[1])];
    let end_vertices = [edge.end_vertex, topology.add_vertex(end_points[1])];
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
    // 所选边的源槽位在结果拓扑中演化为第一条切向 rail，避免保留已被替换的孤边。
    rewrite_line(topology, edge_id, start_vertices[0], end_vertices[0]);
    let first_tangent = edge_id;
    let second_tangent = add_line(topology, start_vertices[1], end_vertices[1]);
    let start_arc = add_end_arc(
        topology,
        start.face,
        geometry,
        radius,
        start_vertices[1],
        start_vertices[0],
        tolerance,
    )?;
    let end_arc = add_end_arc(
        topology,
        end.face,
        geometry,
        radius,
        end_vertices[0],
        end_vertices[1],
        tolerance,
    )?;
    replace_face_edge(topology, side_faces[0], edge_id, first_tangent)?;
    replace_face_edge(topology, side_faces[1], edge_id, second_tangent)?;
    insert_end_arc(topology, start.face, start.boundary_edges, start_arc)?;
    insert_end_arc(topology, end.face, end.boundary_edges, end_arc)?;

    let blend_loop = topology.add_loop(true);
    topology.loops[blend_loop.0].edges = vec![
        OrientedEdge::forward(first_tangent),
        OrientedEdge::forward(end_arc),
        OrientedEdge::reversed(second_tangent),
        OrientedEdge::forward(start_arc),
    ];
    let cylinder = CylindricalSurface::new(geometry.center_origin, geometry.axis, radius);
    let blend_face = topology.add_face(SurfaceGeometry::Cylinder(cylinder), blend_loop);
    topology.faces[blend_face.0].orientation =
        opposite_face_orientation(topology, side_faces[0], first_tangent)?;
    let shell = topology
        .shells
        .iter_mut()
        .filter(|shell| side_faces.iter().all(|face| shell.faces.contains(face)))
        .collect::<Vec<_>>();
    if shell.len() != 1 {
        return Err(kernel(
            "FILLET_SHELL_TOPOLOGY",
            "圆角局部相邻面必须同属唯一实体外壳",
        ));
    }
    shell
        .into_iter()
        .next()
        .expect("长度已验证")
        .add_face(blend_face);

    let mut changed_edges = vec![
        start.boundary_edges[0],
        start.boundary_edges[1],
        end.boundary_edges[0],
        end.boundary_edges[1],
        first_tangent,
        second_tangent,
        start_arc,
        end_arc,
    ];
    changed_edges.sort_by_key(|edge| edge.0);
    changed_edges.dedup();
    refresh_pcurves(topology, blend_face, &changed_edges, tolerance)?;
    populate_blend_pcurves(
        topology,
        blend_face,
        blend_loop,
        cylinder,
        [first_tangent, end_arc, second_tangent, start_arc],
        [
            start_vertices[0],
            end_vertices[0],
            start_vertices[1],
            end_vertices[1],
        ],
        tolerance,
    )?;
    let generated = core::iter::once(ExactResolvedSubshape::Face(blend_face))
        .chain(
            [first_tangent, second_tangent, start_arc, end_arc]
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
