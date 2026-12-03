//! 共顶点直棱圆角的可扩展角补片执行框架。

pub(crate) mod continuity;
mod geometry;
mod result;
pub(super) mod setback;
mod sphere_pcurve;
mod strategy;
mod topology;

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_surface::CylindricalSurface;
use rcmg_topo::{BRepTopology, EdgeId, FaceId, SurfaceGeometry, VertexId};

use crate::{
    ExactFeatureError, ExactFeatureKernelResult, ExactResolvedSubshape, ExactSubshapeReference,
};

use super::corner_network::CornerNetwork;
use super::local::{
    EndNeighborhood, add_end_arc, add_line, end_neighborhood, insert_end_arc,
    populate_blend_pcurves, replace_face_edge, retarget_line_edge,
};
use super::{FilletGeometry, adjacent_faces, kernel, outward_plane_normal, refresh_pcurves};
use geometry::{add_common_arc, patch_sphere, rolling_ball_center, tangent_vertex};
use result::{PatchResultAssembly, finalize_patch_result};
use sphere_pcurve::populate_sphere_patch_pcurves;
use topology::{
    add_face_to_common_shell, oriented_loop_against_existing_faces, oriented_sphere_loop,
};

struct CylinderPatch {
    face: FaceId,
    loop_id: rcmg_topo::LoopId,
    cylinder: CylindricalSurface<f32>,
    edges: [EdgeId; 4],
    vertices: [VertexId; 4],
}

struct EdgePatch {
    affected_faces: Vec<FaceId>,
    generated_edges: [EdgeId; 4],
    common_arc: EdgeId,
    side_faces: [FaceId; 2],
    side_rails: [EdgeId; 2],
    cylinder: CylinderPatch,
}

struct EdgePatchPlan {
    edge: EdgeId,
    side_faces: [FaceId; 2],
    far: EndNeighborhood,
}

/// 一次角点圆角事务的不可变输入。
#[derive(Clone, Copy)]
pub(super) struct CornerExecution<'a> {
    pub(super) input: &'a BRepTopology,
    pub(super) deleted: &'a [ExactSubshapeReference],
    pub(super) selected: &'a [EdgeId],
    pub(super) geometries: &'a [FilletGeometry],
    pub(super) network: &'a CornerNetwork,
    pub(super) radius: f32,
    pub(super) variable_stations: Option<&'a [(f32, f32)]>,
    pub(super) tolerance: f32,
}

struct EdgePatchRequest<'a> {
    plan: &'a EdgePatchPlan,
    geometry: &'a FilletGeometry,
    corner_vertex: VertexId,
    center: XYZ<f32>,
    radius: f32,
    tangent_vertices: &'a [(FaceId, VertexId)],
    tolerance: f32,
}

/// 执行一个当前已认证的角点网络；任何失败都只丢弃内部克隆。
pub(super) fn execute_corner_network(
    request: CornerExecution<'_>,
) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
    if request.network.nodes.len() != 1 {
        return Err(kernel(
            "FILLET_CORNER_NETWORK",
            "当前角补片事务一次只接受一个互不耦合的角点网络",
        ));
    }
    if request.variable_stations.is_some() {
        return Err(kernel(
            "FILLET_CORNER_VARIABLE_PATCH",
            "变半径共点角需要端部半径兼容和非球面 setback 补片",
        ));
    }
    strategy::execute(request, &request.network.nodes[0])
}

pub(super) fn execute_trihedral(
    request: CornerExecution<'_>,
    corner_vertex: VertexId,
    support_faces: &[FaceId],
) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
    let CornerExecution {
        input,
        deleted,
        selected,
        geometries,
        radius,
        tolerance,
        ..
    } = request;
    let corner = input.vertices[corner_vertex.0].point;
    let normals = support_faces
        .iter()
        .map(|face| outward_plane_normal(input, *face))
        .collect::<Result<Vec<_>, _>>()?;
    let center = rolling_ball_center(corner, &normals, radius, tolerance)?;
    let edge_plans = selected
        .iter()
        .copied()
        .zip(geometries)
        .map(|(edge, geometry)| edge_patch_plan(input, edge, geometry, corner_vertex, tolerance))
        .collect::<Result<Vec<_>, _>>()?;
    let mut topology = input.clone();
    let tangent_vertices = support_faces
        .iter()
        .copied()
        .zip(normals.iter().copied())
        .map(|(face, normal)| (face, topology.add_vertex(center + normal * radius)))
        .collect::<Vec<_>>();
    let mut patches = Vec::with_capacity(3);
    for (plan, geometry) in edge_plans.iter().zip(geometries) {
        patches.push(build_edge_patch(
            &mut topology,
            EdgePatchRequest {
                plan,
                geometry,
                corner_vertex,
                center,
                radius,
                tangent_vertices: &tangent_vertices,
                tolerance,
            },
        )?);
    }
    let sphere_loop = topology.add_loop(true);
    let common_arcs = patches
        .iter()
        .map(|patch| patch.common_arc)
        .collect::<Vec<_>>();
    topology.loops[sphere_loop.0].edges =
        oriented_sphere_loop(&topology, &common_arcs, center, tolerance)?;
    let sphere = patch_sphere(center, radius, &normals)?;
    let sphere_face = topology.add_face(SurfaceGeometry::Sphere(sphere), sphere_loop);
    add_face_to_common_shell(&mut topology, support_faces, sphere_face)?;

    let mut changed_edges = patches
        .iter()
        .flat_map(|patch| patch.generated_edges)
        .collect::<Vec<_>>();
    changed_edges.extend(common_arcs.iter().copied());
    changed_edges.sort_by_key(|edge| edge.0);
    changed_edges.dedup();
    let regular_changed_edges = changed_edges
        .iter()
        .copied()
        .filter(|edge| !common_arcs.contains(edge))
        .collect::<Vec<_>>();
    refresh_pcurves(
        &mut topology,
        patches[0].cylinder.face,
        &regular_changed_edges,
        tolerance,
    )?;
    for patch in &patches {
        populate_blend_pcurves(
            &mut topology,
            patch.cylinder.face,
            patch.cylinder.loop_id,
            patch.cylinder.cylinder,
            patch.cylinder.edges,
            patch.cylinder.vertices,
            tolerance,
        )?;
    }
    populate_sphere_patch_pcurves(&mut topology, sphere_face, sphere_loop, sphere, tolerance)?;

    let mut affected_faces = support_faces.to_vec();
    affected_faces.extend(
        patches
            .iter()
            .flat_map(|patch| patch.affected_faces.iter().copied()),
    );
    let generated_shapes = patches
        .iter()
        .map(|patch| ExactResolvedSubshape::Face(patch.cylinder.face))
        .chain(core::iter::once(ExactResolvedSubshape::Face(sphere_face)))
        .chain(
            changed_edges
                .iter()
                .copied()
                .map(ExactResolvedSubshape::Edge),
        )
        .collect::<Vec<_>>();
    finalize_patch_result(PatchResultAssembly {
        input,
        topology,
        deleted,
        affected_faces,
        modified_edges: Vec::new(),
        generated_shapes,
        tolerance,
    })
}

fn edge_patch_plan(
    topology: &BRepTopology,
    edge_id: EdgeId,
    geometry: &FilletGeometry,
    corner_vertex: VertexId,
    tolerance: f32,
) -> Result<EdgePatchPlan, ExactFeatureError> {
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(ExactFeatureError::InvalidInput)?;
    let far_vertex = if edge.start_vertex == corner_vertex {
        edge.end_vertex
    } else if edge.end_vertex == corner_vertex {
        edge.start_vertex
    } else {
        return Err(ExactFeatureError::InvalidInput);
    };
    let adjacent = adjacent_faces(topology, edge_id);
    let side_faces: [FaceId; 2] = adjacent
        .try_into()
        .map_err(|_| kernel("FILLET_CORNER_NON_MANIFOLD", "角点边必须恰好邻接两张支撑面"))?;
    let far = end_neighborhood(
        topology,
        edge_id,
        &side_faces,
        far_vertex,
        geometry.axis,
        tolerance,
    )?;
    Ok(EdgePatchPlan {
        edge: edge_id,
        side_faces,
        far,
    })
}

fn build_edge_patch(
    topology: &mut BRepTopology,
    request: EdgePatchRequest<'_>,
) -> Result<EdgePatch, ExactFeatureError> {
    let EdgePatchRequest {
        plan,
        geometry,
        corner_vertex,
        center,
        radius,
        tangent_vertices,
        tolerance,
    } = request;
    let edge_id = plan.edge;
    let edge = topology.edges[edge_id.0].clone();
    let corner_is_start = edge.start_vertex == corner_vertex;
    if !corner_is_start && edge.end_vertex != corner_vertex {
        return Err(ExactFeatureError::InvalidInput);
    }
    let corner_offset = (center - topology.vertices[corner_vertex.0].point).dot(geometry.axis);
    let axis_parameter = (center - geometry.center_origin).dot(geometry.axis);
    let center_residual =
        (center - geometry.center_origin - geometry.axis * axis_parameter).length();
    if center_residual > tolerance * 16.0
        || (corner_is_start && corner_offset <= tolerance)
        || (!corner_is_start && corner_offset >= -tolerance)
    {
        return Err(kernel(
            "FILLET_CORNER_GEOMETRY",
            "rolling-ball 球心不在选择边的内偏圆柱轴线上",
        ));
    }
    let side_faces = plan.side_faces;
    let common_vertices = [
        tangent_vertex(tangent_vertices, side_faces[0])?,
        tangent_vertex(tangent_vertices, side_faces[1])?,
    ];
    let distance = radius / (geometry.interior_angle * 0.5).tan();
    let common_source = topology.vertices[corner_vertex.0].point + geometry.axis * corner_offset;
    let expected = [
        common_source + geometry.first_inward * distance,
        common_source + geometry.second_inward * distance,
    ];
    if expected.iter().zip(common_vertices).any(|(point, vertex)| {
        (topology.vertices[vertex.0].point - *point).length() > tolerance * 16.0
    }) {
        return Err(kernel(
            "FILLET_CORNER_TANGENCY",
            "球面补片与圆柱、支撑面的公共切点不一致",
        ));
    }
    let far_vertex = if corner_is_start {
        edge.end_vertex
    } else {
        edge.start_vertex
    };
    let far = plan.far;
    let far_source = if corner_is_start {
        geometry.source_end
    } else {
        geometry.source_start
    };
    let far_vertices = [
        topology.add_vertex(far_source + geometry.first_inward * distance),
        topology.add_vertex(far_source + geometry.second_inward * distance),
    ];
    for (boundary_edge, new_vertex) in far.boundary_edges.into_iter().zip(far_vertices) {
        retarget_line_edge(topology, boundary_edge, far_vertex, new_vertex)?;
    }
    let (start_vertices, end_vertices) = if corner_is_start {
        (common_vertices, far_vertices)
    } else {
        (far_vertices, common_vertices)
    };
    let first_rail = add_line(topology, start_vertices[0], end_vertices[0]);
    let second_rail = add_line(topology, start_vertices[1], end_vertices[1]);
    let far_arc = if corner_is_start {
        add_end_arc(
            topology,
            far.face,
            geometry,
            radius,
            end_vertices[0],
            end_vertices[1],
            tolerance,
        )?
    } else {
        add_end_arc(
            topology,
            far.face,
            geometry,
            radius,
            start_vertices[1],
            start_vertices[0],
            tolerance,
        )?
    };
    let common_arc = add_common_arc(
        topology,
        geometry,
        center,
        radius,
        if corner_is_start {
            common_vertices[1]
        } else {
            common_vertices[0]
        },
        if corner_is_start {
            common_vertices[0]
        } else {
            common_vertices[1]
        },
        tolerance,
    )?;
    replace_face_edge(topology, side_faces[0], edge_id, first_rail)?;
    replace_face_edge(topology, side_faces[1], edge_id, second_rail)?;
    insert_end_arc(topology, far.face, far.boundary_edges, far_arc)?;
    let (start_arc, end_arc) = if corner_is_start {
        (common_arc, far_arc)
    } else {
        (far_arc, common_arc)
    };
    let loop_id = topology.add_loop(true);
    topology.loops[loop_id.0].edges = oriented_loop_against_existing_faces(
        topology,
        &[first_rail, end_arc, second_rail, start_arc],
        rcmg_topo::FaceOrientation::Forward,
    )?;
    let cylinder = CylindricalSurface::new(geometry.center_origin, geometry.axis, radius);
    let face = topology.add_face(SurfaceGeometry::Cylinder(cylinder), loop_id);
    add_face_to_common_shell(topology, &side_faces, face)?;
    Ok(EdgePatch {
        affected_faces: vec![side_faces[0], side_faces[1], far.face],
        generated_edges: [first_rail, second_rail, far_arc, common_arc],
        common_arc,
        side_faces,
        side_rails: [first_rail, second_rail],
        cylinder: CylinderPatch {
            face,
            loop_id,
            cylinder,
            edges: [first_rail, end_arc, second_rail, start_arc],
            vertices: [
                start_vertices[0],
                end_vertices[0],
                start_vertices[1],
                end_vertices[1],
            ],
        },
    })
}
