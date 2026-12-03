//! 两边 G1 setback 的事务化 B-Rep 装配。

extern crate alloc;

use alloc::{format, vec, vec::Vec};
use rcmg_topo::{FaceOrientation, SurfaceGeometry};

use crate::{ExactFeatureError, ExactFeatureKernelResult, ExactResolvedSubshape};

use super::super::super::corner_network::CornerNode;
use super::super::super::{
    kernel, kernel_display,
    local::{insert_end_arc, populate_blend_pcurves, retarget_line_edge},
    outward_plane_normal, refresh_pcurves,
};
use super::super::{
    CornerExecution, EdgePatchRequest, build_edge_patch,
    continuity::{FaceSeam, evaluate_common_edge_continuity_interior},
    edge_patch_plan,
    geometry::{patch_sphere, rolling_ball_center, tangent_vertex},
    result::{PatchResultAssembly, finalize_patch_result},
    sphere_pcurve::populate_sphere_patch_pcurves,
    topology::{
        add_face_to_common_shell, oriented_loop_against_existing_faces, oriented_sphere_loop,
    },
};
use super::pcurve::{add_cubic_bezier_edge, populate_and_certify};
use super::transition::{G1SetbackInput, G1SetbackTransition};
use super::{SetbackPlan, certify_existing_g1_seams, unique_side_rail};

pub(crate) fn execute_two_edge_g1_setback(
    request: CornerExecution<'_>,
    node: &CornerNode,
) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
    if request.selected.len() != 2 || node.edges.len() != 2 || node.support_faces.len() != 3 {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_SELECTION",
            "两边 G1 setback 必须选择完整三面角中的两条相邻边",
        ));
    }
    let plan = SetbackPlan::analyze(request.input, node, request.tolerance)?;
    let corner = request.input.vertices[node.vertex.0].point;
    let normals = node
        .support_faces
        .iter()
        .map(|face| outward_plane_normal(request.input, *face))
        .collect::<Result<Vec<_>, _>>()?;
    let center = rolling_ball_center(corner, &normals, request.radius, request.tolerance)?;
    let setback_distance = (center - corner).dot(plan.closure_axis);
    let closure_edge = &request.input.edges[plan.closure_edge.0];
    let closure_length = (request.input.vertices[closure_edge.end_vertex.0].point
        - request.input.vertices[closure_edge.start_vertex.0].point)
        .length();
    if setback_distance <= request.tolerance
        || setback_distance >= closure_length - request.tolerance
    {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_RANGE",
            "setback 截面超出未选闭合边的有效长度",
        ));
    }
    let setback_point = corner + plan.closure_axis * setback_distance;
    let edge_plans = request
        .selected
        .iter()
        .copied()
        .zip(request.geometries)
        .map(|(edge, geometry)| {
            edge_patch_plan(
                request.input,
                edge,
                geometry,
                node.vertex,
                request.tolerance,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut topology = request.input.clone();
    let tangent_vertices = node
        .support_faces
        .iter()
        .copied()
        .zip(normals.iter().copied())
        .map(|(face, normal)| (face, topology.add_vertex(center + normal * request.radius)))
        .collect::<Vec<_>>();
    let mut patches = Vec::with_capacity(2);
    for (edge_plan, geometry) in edge_plans.iter().zip(request.geometries) {
        patches.push(build_edge_patch(
            &mut topology,
            EdgePatchRequest {
                plan: edge_plan,
                geometry,
                corner_vertex: node.vertex,
                center,
                radius: request.radius,
                tangent_vertices: &tangent_vertices,
                tolerance: request.tolerance,
            },
        )?);
    }

    let setback_vertex = topology.add_vertex(setback_point);
    retarget_line_edge(
        &mut topology,
        plan.closure_edge,
        node.vertex,
        setback_vertex,
    )?;
    let outer_vertices = plan
        .outer_faces
        .map(|face| tangent_vertex(&tangent_vertices, face))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    let outer_vertices: [rcmg_topo::VertexId; 2] = outer_vertices
        .try_into()
        .expect("两张外侧面必须对应两个切点");
    let outer_points = outer_vertices.map(|vertex| topology.vertices[vertex.0].point);
    let outer_normals = [
        outward_plane_normal(request.input, plan.outer_faces[0])?,
        outward_plane_normal(request.input, plan.outer_faces[1])?,
    ];
    let transition = G1SetbackTransition::build(G1SetbackInput {
        center,
        radius: request.radius,
        closure_axis: plan.closure_axis,
        corner,
        setback: setback_point,
        arc_endpoints: outer_points,
        outer_normals,
        tolerance: request.tolerance,
    })?;
    let connectors = [
        add_cubic_bezier_edge(
            &mut topology,
            outer_vertices[0],
            setback_vertex,
            transition.connectors[0],
            transition.connector_weights[0],
            true,
        ),
        add_cubic_bezier_edge(
            &mut topology,
            outer_vertices[1],
            setback_vertex,
            transition.connectors[1],
            transition.connector_weights[1],
            true,
        ),
    ];
    for (face, connector) in plan.outer_faces.into_iter().zip(connectors) {
        let rail = unique_side_rail(&patches, face)?;
        insert_end_arc(&mut topology, face, [rail, plan.closure_edge], connector)?;
    }
    let setback_arc = add_cubic_bezier_edge(
        &mut topology,
        outer_vertices[0],
        outer_vertices[1],
        transition.arc,
        transition.arc_weights,
        false,
    );

    let sphere_edges = [patches[0].common_arc, patches[1].common_arc, setback_arc];
    let sphere_loop = topology.add_loop(true);
    topology.loops[sphere_loop.0].edges =
        oriented_sphere_loop(&topology, &sphere_edges, center, request.tolerance)?;
    let sphere = patch_sphere(center, request.radius, &normals)?;
    let sphere_face = topology.add_face(SurfaceGeometry::Sphere(sphere), sphere_loop);
    add_face_to_common_shell(&mut topology, &node.support_faces, sphere_face)?;

    let mut changed_edges = patches
        .iter()
        .flat_map(|patch| patch.generated_edges)
        .chain(connectors)
        .chain([setback_arc, plan.closure_edge])
        .collect::<Vec<_>>();
    changed_edges.sort_by_key(|edge| edge.0);
    changed_edges.dedup();
    let regular_changed_edges = changed_edges
        .iter()
        .copied()
        .filter(|edge| !sphere_edges.contains(edge))
        .collect::<Vec<_>>();
    refresh_pcurves(
        &mut topology,
        patches[0].cylinder.face,
        &regular_changed_edges,
        request.tolerance,
    )?;
    for patch in &patches {
        populate_blend_pcurves(
            &mut topology,
            patch.cylinder.face,
            patch.cylinder.loop_id,
            patch.cylinder.cylinder,
            patch.cylinder.edges,
            patch.cylinder.vertices,
            request.tolerance,
        )?;
    }
    populate_sphere_patch_pcurves(
        &mut topology,
        sphere_face,
        sphere_loop,
        sphere,
        request.tolerance,
    )?;

    let raw_boundary_normal = transition
        .surface
        .normal(0.0, 0.5)
        .map_err(|_| kernel("FILLET_CORNER_SETBACK_G1_NORMAL", "补片开放边法向退化"))?;
    let orientation = if raw_boundary_normal.dot(outer_normals[0]) >= 0.0 {
        FaceOrientation::Forward
    } else {
        FaceOrientation::Reversed
    };
    let transition_loop = topology.add_loop(true);
    topology.loops[transition_loop.0].edges = oriented_loop_against_existing_faces(
        &topology,
        &[connectors[0], connectors[1], setback_arc],
        orientation,
    )?;
    let transition_face = topology.add_face(
        SurfaceGeometry::RationalTriangularBezier(transition.surface),
        transition_loop,
    );
    topology.faces[transition_face.0].orientation = orientation;
    add_face_to_common_shell(&mut topology, &node.support_faces, transition_face)?;
    let boundary_residual = populate_and_certify(
        &mut topology,
        transition_face,
        transition_loop,
        connectors,
        setback_arc,
        request.tolerance,
    )?;

    let existing = certify_existing_g1_seams(&topology, &patches, sphere_face, request.tolerance)?;
    certify_transition_seams(
        &topology,
        [
            FaceSeam {
                edge: connectors[0],
                faces: [transition_face, plan.outer_faces[0]],
            },
            FaceSeam {
                edge: connectors[1],
                faces: [transition_face, plan.outer_faces[1]],
            },
            FaceSeam {
                edge: setback_arc,
                faces: [transition_face, sphere_face],
            },
        ],
        request.tolerance,
    )?;

    let mut affected_faces = node.support_faces.clone();
    affected_faces.extend(
        patches
            .iter()
            .flat_map(|patch| patch.affected_faces.iter().copied()),
    );
    let generated_shapes = patches
        .iter()
        .map(|patch| ExactResolvedSubshape::Face(patch.cylinder.face))
        .chain([
            ExactResolvedSubshape::Face(sphere_face),
            ExactResolvedSubshape::Face(transition_face),
        ])
        .chain(
            changed_edges
                .iter()
                .copied()
                .filter(|edge| *edge != plan.closure_edge)
                .map(ExactResolvedSubshape::Edge),
        )
        .collect::<Vec<_>>();
    let mut result = finalize_patch_result(PatchResultAssembly {
        input: request.input,
        topology,
        deleted: request.deleted,
        affected_faces,
        modified_edges: vec![plan.closure_edge],
        generated_shapes,
        tolerance: request.tolerance,
    })?;
    result.diagnostics.push(format!(
        "FILLET_CORNER_G1_SETBACK: boundary={:e}; tangent_intersection={:e}; plane_layer={:e}; sphere_polar={:e}; sphere_mid_ratio={:e}; existing(position={:e}, angle={:e}); 三个参数角点为经证明的孤立退化点，开放边界保持 G1",
        boundary_residual,
        transition.certificate.tangent_intersection_residual,
        transition.certificate.maximum_plane_layer_residual,
        transition.certificate.maximum_sphere_polar_residual,
        transition.certificate.sphere_midpoint_derivative_ratio,
        existing.0,
        existing.1,
    ));
    Ok(result)
}

fn certify_transition_seams(
    topology: &rcmg_topo::BRepTopology,
    seams: [FaceSeam; 3],
    position_tolerance: f32,
) -> Result<(), ExactFeatureError> {
    const ANGULAR_TOLERANCE: f32 = 2.0e-3;
    for seam in seams {
        let report = evaluate_common_edge_continuity_interior(topology, seam)?;
        if !report.is_g1(position_tolerance, ANGULAR_TOLERANCE) {
            return Err(kernel_display(
                "FILLET_CORNER_SETBACK_G1_VALIDATION",
                format_args!(
                    "有理三角过渡公共边复核失败：seam={:?}, position={:e}, oriented_angle={:e}, tangent_plane_angle={:e}, samples={:?}",
                    report.seam,
                    report.max_position_residual(),
                    report.max_normal_angle(),
                    report.max_tangent_plane_angle(),
                    report.samples,
                ),
            ));
        }
    }
    Ok(())
}
