//! 直棱柱流形边的恒定半径 G1 精确圆柱圆角内核。

mod corner_network;
mod corner_patch;
mod geometry;
mod local;
mod local_variable;
mod variable;

#[cfg(test)]
mod tests;

extern crate alloc;

use alloc::{boxed::Box, format, string::String, vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{BRepPCurve, BRepTopology, EdgeId, FaceId, SurfaceGeometry};

use crate::{
    ExactBlendContinuity, ExactFeatureCapabilities, ExactFeatureDefinition, ExactFeatureError,
    ExactFeatureKernel, ExactFeatureKernelResult, ExactFeatureKind, ExactFeatureRegistry,
    ExactFilletCornerMode, ExactIntersectionCurve3, ExactRadiusLaw, ExactResolvedSubshape,
    ExactSubshapeReference, IntersectionMaterializeOptions,
    exact_intersection_pcurve::projected_pcurve,
};

use geometry::{
    FilletGeometry, exact_face_plane, fillet_geometry, outward_plane_normal,
    validate_radius_clearance,
};

/// 直棱柱边恒定半径圆角内核。
pub struct ExactPrismaticFilletKernel {
    tolerance: f32,
}

impl ExactPrismaticFilletKernel {
    /// 使用给定容差创建特征内核或空注册表。
    pub fn new(tolerance: f32) -> Result<Self, ExactFeatureError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            Err(ExactFeatureError::InvalidInput)
        } else {
            Ok(Self { tolerance })
        }
    }
}

impl ExactFeatureKernel for ExactPrismaticFilletKernel {
    fn kind(&self) -> ExactFeatureKind {
        ExactFeatureKind::Fillet
    }

    fn capabilities(&self) -> ExactFeatureCapabilities {
        ExactFeatureCapabilities {
            variable_law: true,
            curvature_continuity: false,
            tangent_propagation: false,
            multi_selection: true,
        }
    }

    fn validation_tolerance(&self) -> f32 {
        self.tolerance
    }

    fn execute(
        &self,
        input: &BRepTopology,
        definition: &ExactFeatureDefinition,
    ) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
        let ExactFeatureDefinition::Fillet(definition) = definition else {
            return Err(ExactFeatureError::InvalidInput);
        };
        if definition.continuity != ExactBlendContinuity::TangentG1
            || definition.corner_mode != ExactFilletCornerMode::RollingBall
            || definition.tangent_propagation
        {
            return Err(kernel(
                "FILLET_CAPABILITY",
                "直棱柱圆角仅支持 G1 滚球且不传播切边",
            ));
        }
        let (radius, maximum_radius, variable_stations) = match &definition.radius {
            ExactRadiusLaw::Constant(radius) => (*radius, *radius, None),
            ExactRadiusLaw::Stations(stations) => (
                stations[0].radius,
                stations
                    .iter()
                    .map(|station| station.radius)
                    .fold(f32::NEG_INFINITY, f32::max),
                Some(
                    stations
                        .iter()
                        .map(|station| (station.parameter, station.radius))
                        .collect::<Vec<_>>(),
                ),
            ),
        };
        let selected = resolve_edges(input, &definition.edges)?;
        let corner_network = corner_network::CornerNetwork::analyze(input, &selected)?;
        if corner_network
            .nodes
            .iter()
            .any(|node| node.kind == corner_network::CornerPatchKind::TwoEdgeG1Setback)
        {
            return Err(kernel(
                "FILLET_CORNER_SETBACK_G1_VALIDATION",
                "两边 setback 尚无可同时证明 G1、无折叠和流形闭合的通用补片",
            ));
        }
        let geometries = selected
            .iter()
            .map(|edge_id| {
                let geometry = fillet_geometry(input, *edge_id, radius, self.tolerance)?;
                validate_prismatic_ends(input, *edge_id, geometry.axis, self.tolerance)?;
                Ok(geometry)
            })
            .collect::<Result<Vec<_>, ExactFeatureError>>()?;
        for (edge_id, geometry) in selected.iter().zip(&geometries) {
            validate_radius_clearance(input, *edge_id, geometry, maximum_radius, self.tolerance)?;
        }
        if corner_network.has_corners() {
            return corner_patch::execute_corner_network(corner_patch::CornerExecution {
                input,
                deleted: &definition.edges,
                selected: &selected,
                geometries: &geometries,
                network: &corner_network,
                radius,
                variable_stations: variable_stations.as_deref(),
                tolerance: self.tolerance,
            });
        }
        let tangent_distances = geometries
            .iter()
            .map(|geometry| radius / (geometry.interior_angle * 0.5).tan())
            .collect::<Vec<_>>();
        if variable_stations.is_none() {
            return local::execute_constant_fillet(
                input,
                &definition.edges,
                &selected,
                &geometries,
                radius,
                &tangent_distances,
                self.tolerance,
            );
        }
        local_variable::execute_variable_fillet(
            input,
            &definition.edges,
            &selected,
            &geometries,
            variable_stations.as_deref().expect("分支已验证变半径站点"),
            self.tolerance,
        )
    }
}

/// 向精确特征注册表安装直棱柱圆角内核。
pub fn register_exact_prismatic_fillet_kernel(
    registry: &mut ExactFeatureRegistry,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    registry.register(Box::new(ExactPrismaticFilletKernel::new(tolerance)?))
}

fn resolve_edges(
    topology: &BRepTopology,
    references: &[ExactSubshapeReference],
) -> Result<Vec<EdgeId>, ExactFeatureError> {
    let mut result = Vec::with_capacity(references.len());
    for reference in references {
        let ExactResolvedSubshape::Edge(edge) = reference
            .resolve(topology)
            .map_err(ExactFeatureError::Selection)?
        else {
            return Err(ExactFeatureError::InvalidInput);
        };
        if result.contains(&edge) {
            return Err(kernel("FILLET_DUPLICATE_EDGE", "圆角选择包含重复边"));
        }
        result.push(edge);
    }
    Ok(result)
}

fn validate_prismatic_ends(
    topology: &BRepTopology,
    edge_id: EdgeId,
    axis: XYZ<f32>,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    let edge = &topology.edges[edge_id.0];
    let side_faces = adjacent_faces(topology, edge_id);
    for vertex_id in [edge.start_vertex, edge.end_vertex] {
        let end_faces = topology
            .faces
            .iter()
            .filter(|face| {
                !side_faces.contains(&face.id) && face_contains_vertex(topology, face.id, vertex_id)
            })
            .map(|face| face.id)
            .collect::<Vec<_>>();
        if end_faces.len() != 1
            || outward_plane_normal(topology, end_faces[0])?
                .dot(axis)
                .abs()
                <= tolerance
        {
            return Err(kernel(
                "FILLET_END_TOPOLOGY",
                "圆角要求每个边端点只有一个不平行于边轴的平面端面",
            ));
        }
    }
    Ok(())
}

fn refresh_pcurves(
    topology: &mut BRepTopology,
    blend_face: FaceId,
    changed_edges: &[EdgeId],
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    let mut faces = topology
        .faces
        .iter()
        .filter(|face| {
            face.id == blend_face
                || face_loops(topology, face.id).iter().any(|loop_id| {
                    topology.loops[loop_id.0]
                        .edges
                        .iter()
                        .any(|edge| changed_edges.contains(&edge.edge_id))
                })
        })
        .map(|face| face.id)
        .collect::<Vec<_>>();
    faces.sort_by_key(|face| face.0);
    faces.dedup();
    topology
        .pcurves
        .retain(|pcurve| !faces.contains(&pcurve.face_id));
    let options = IntersectionMaterializeOptions {
        geometric_tolerance: tolerance,
        parameter_tolerance: tolerance,
        surface_tolerance: tolerance,
        max_depth: 20,
    };
    for face_id in faces {
        if face_id == blend_face
            && matches!(
                topology.faces[face_id.0].surface,
                SurfaceGeometry::CurveLoft { .. }
            )
        {
            let loop_id = topology.faces[face_id.0].outer_loop;
            crate::populate_rectangular_face_pcurves(
                topology,
                face_id,
                loop_id,
                [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            )
            .map_err(|error| kernel_display("FILLET_LOFT_PCURVE", error))?;
            continue;
        }
        let surface =
            crate::ExactAnalyticSurface::from_geometry(&topology.faces[face_id.0].surface)
                .ok_or_else(|| kernel("FILLET_PCURVE_SURFACE", "圆角受影响面不是可投影解析曲面"))?;
        for loop_id in face_loops(topology, face_id) {
            let edges = topology.loops[loop_id.0].edges.clone();
            for (edge_index, occurrence) in edges.into_iter().enumerate() {
                let edge = &topology.edges[occurrence.edge_id.0];
                let parameter_range = edge.parameter_range;
                let curve = projected_pcurve(&edge.curve, parameter_range, surface, options)
                    .map_err(|error| ExactFeatureError::Kernel {
                        code: String::from("FILLET_PCURVE"),
                        message: format!(
                            "受影响面 {face_id:?}/环 {loop_id:?}/边 {:?} 无法重建参数曲线: {error}; 曲面={:?}; 曲线={:?}; 参数={parameter_range:?}",
                            occurrence.edge_id,
                            topology.faces[face_id.0].surface,
                            edge.curve,
                        ),
                    })?;
                topology.add_pcurve(BRepPCurve {
                    face_id,
                    loop_id,
                    edge_index,
                    edge_id: occurrence.edge_id,
                    curve,
                    parameter_range,
                });
            }
        }
    }
    Ok(())
}

fn adjacent_faces(topology: &BRepTopology, edge_id: EdgeId) -> Vec<FaceId> {
    topology
        .faces
        .iter()
        .filter(|face| {
            face_loops(topology, face.id).iter().any(|loop_id| {
                topology.loops[loop_id.0]
                    .edges
                    .iter()
                    .any(|edge| edge.edge_id == edge_id)
            })
        })
        .map(|face| face.id)
        .collect()
}
fn face_loops(topology: &BRepTopology, face_id: FaceId) -> Vec<rcmg_topo::LoopId> {
    let face = &topology.faces[face_id.0];
    let mut result = vec![face.outer_loop];
    result.extend_from_slice(&face.inner_loops);
    result
}
fn face_contains_vertex(
    topology: &BRepTopology,
    face_id: FaceId,
    vertex_id: rcmg_topo::VertexId,
) -> bool {
    face_loops(topology, face_id).iter().any(|loop_id| {
        topology.loops[loop_id.0].edges.iter().any(|item| {
            let edge = &topology.edges[item.edge_id.0];
            edge.start_vertex == vertex_id || edge.end_vertex == vertex_id
        })
    })
}
fn conic_range(
    curve: &ExactIntersectionCurve3,
    start: XYZ<f32>,
    end: XYZ<f32>,
) -> Result<(f32, f32), ExactFeatureError> {
    let (start_parameter, end_parameter) = match curve {
        ExactIntersectionCurve3::Circle(circle) => {
            let reference = circle_reference(circle.normal);
            let second = circle.normal.cross(reference);
            let first_delta = start - circle.center;
            let second_delta = end - circle.center;
            (
                first_delta.dot(second).atan2(first_delta.dot(reference)),
                second_delta.dot(second).atan2(second_delta.dot(reference)),
            )
        }
        ExactIntersectionCurve3::Ellipse(ellipse) => {
            let first_delta = start - ellipse.center;
            let second_delta = end - ellipse.center;
            let uu = ellipse.axis_u.dot(ellipse.axis_u);
            let vv = ellipse.axis_v.dot(ellipse.axis_v);
            (
                (first_delta.dot(ellipse.axis_v) / vv).atan2(first_delta.dot(ellipse.axis_u) / uu),
                (second_delta.dot(ellipse.axis_v) / vv)
                    .atan2(second_delta.dot(ellipse.axis_u) / uu),
            )
        }
        _ => return Err(kernel("FILLET_END_PARAMETER", "圆角端部截线不是圆锥曲线")),
    };
    let mut delta = end_parameter - start_parameter;
    while delta > core::f32::consts::PI {
        delta -= core::f32::consts::TAU;
    }
    while delta < -core::f32::consts::PI {
        delta += core::f32::consts::TAU;
    }
    if delta.abs() <= f32::EPSILON {
        return Err(kernel("FILLET_END_PARAMETER", "圆角端部截线参数退化"));
    }
    Ok((start_parameter, start_parameter + delta))
}
fn circle_reference(normal: XYZ<f32>) -> XYZ<f32> {
    let seed = if normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    (seed - normal * seed.dot(normal)).normalize()
}
fn kernel(code: &str, message: &str) -> ExactFeatureError {
    ExactFeatureError::Kernel {
        code: String::from(code),
        message: String::from(message),
    }
}
fn kernel_display(code: &str, error: impl core::fmt::Display) -> ExactFeatureError {
    ExactFeatureError::Kernel {
        code: String::from(code),
        message: format!("{error}"),
    }
}
