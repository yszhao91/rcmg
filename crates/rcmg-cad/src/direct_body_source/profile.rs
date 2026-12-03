//! 原轮廓合同的薄适配；绕向、投影与三角化仍由公共内核处理。

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use rcmg_core::XYZ;
use rcmg_mesh::{PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon};
use rcmg_topo::{BRepTopology, EdgeOrientation, FaceId, LoopId, SurfaceGeometry};

use super::{DirectBodySourceError as Error, types::*, validate};
use crate::exact_planar_pcurve::PlanarCoordinates;
use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion};

pub(super) fn requested(request: &PlanarFaceRequest<'_>) -> Result<ExactProfileRegion, Error> {
    validate::tolerance(request.tolerance)?;
    validate::plane(request.plane)?;
    let u = validate::xyz(request.plane.u_axis);
    let v = validate::xyz(request.plane.v_axis);
    let frame = PlanarCoordinates::try_from_axes(
        validate::xyz(request.plane.origin),
        u,
        v,
        request.tolerance,
    )
    .map_err(Error::PlanarCoordinates)?;
    let convert = |ring: &[[f32; 2]]| {
        ring.iter()
            .enumerate()
            .map(|(index, value)| PlanarPolygonVertex {
                point: [f64::from(value[0]), f64::from(value[1])],
                payload: index,
            })
            .collect::<Vec<_>>()
    };
    let outer = convert(request.outer);
    let holes = request
        .holes
        .iter()
        .map(|ring| convert(ring))
        .collect::<Vec<_>>();
    triangulate_planar_polygon(
        &outer,
        &holes,
        PolygonTriangulationOptions {
            distance_tolerance: f64::from(
                frame
                    .parameter_tolerance()
                    .map_err(Error::PlanarCoordinates)?,
            ),
        },
    )
    .map_err(Error::Polygon)?;
    let origin = validate::xyz(request.plane.origin);
    let build = |ring: &[[f32; 2]], name: String, is_outer| {
        let edges = ring
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let next = ring[(index + 1) % ring.len()];
                let start = origin + u * value[0] + v * value[1];
                let end = origin + u * next[0] + v * next[1];
                ExactProfileEdge {
                    source_name: format!("{name}/edge/{index}"),
                    start,
                    end,
                    curve: rcmg_topo::CurveGeometry::Line { start, end },
                    parameter_range: (0.0, 1.0),
                }
            })
            .collect();
        crate::exact_profile_orientation::canonical_loop(
            &ExactProfileLoop {
                source_name: name,
                edges,
            },
            is_outer,
            origin,
            u,
            v,
            request.tolerance,
        )
        .map_err(Error::Kernel)
    };
    Ok(ExactProfileRegion {
        source_name: "face".into(),
        outer: build(request.outer, "outer".into(), true)?,
        holes: request
            .holes
            .iter()
            .enumerate()
            .map(|(index, ring)| build(ring, format!("hole/{index}"), false))
            .collect::<Result<_, _>>()?,
    })
}

pub(super) struct PreparedFace {
    pub region: ExactProfileRegion,
    pub plane: DirectBodyPlane,
    // 内核的 canonical_loop 只反转边和交换端点，准确追踪原端点身份，不做空间近似。
    pub start_vertices: BTreeMap<String, String>,
}

pub(super) fn from_face<P: rcmg_mesh::PolygonBoundaryPolicy>(
    source: &DirectBodySource,
    topology: &BRepTopology,
    face_id: FaceId,
) -> Result<PreparedFace, Error> {
    let face = &topology.faces[face_id.0];
    let SurfaceGeometry::Plane(plane) = face.surface else {
        return Err(Error::UnsupportedGeometry("面不是Plane"));
    };
    let frame = DirectBodyPlane {
        origin: validate::point(plane.origin),
        u_axis: validate::point(plane.u_axis),
        v_axis: validate::point(plane.v_axis),
    };
    let mut start_vertices = BTreeMap::new();
    let mut build = |loop_id: LoopId, is_outer| {
        let original = &topology.loops[loop_id.0];
        let mut endpoints = BTreeMap::new();
        let mut edges = Vec::with_capacity(original.edges.len());
        for occurrence in &original.edges {
            let edge = &topology.edges[occurrence.edge_id.0];
            let (start_id, end_id, parameter_range) = match occurrence.orientation {
                EdgeOrientation::Forward => {
                    (edge.start_vertex, edge.end_vertex, edge.parameter_range)
                }
                EdgeOrientation::Reversed => (
                    edge.end_vertex,
                    edge.start_vertex,
                    (edge.parameter_range.1, edge.parameter_range.0),
                ),
            };
            let name = source.edges[edge.id.0].id.clone();
            let start = topology.vertices[start_id.0].point;
            let end = topology.vertices[end_id.0].point;
            endpoints.insert(
                name.clone(),
                (
                    start,
                    end,
                    source.vertices[start_id.0].id.clone(),
                    source.vertices[end_id.0].id.clone(),
                ),
            );
            edges.push(ExactProfileEdge {
                source_name: name,
                start,
                end,
                curve: edge.curve.clone(),
                parameter_range,
            });
        }
        let canonical = crate::exact_profile_orientation::canonical_loop_with_boundary::<P>(
            &ExactProfileLoop {
                source_name: source.loops[loop_id.0].id.clone(),
                edges,
            },
            is_outer,
            plane.origin,
            plane.u_axis,
            plane.v_axis,
            source.tolerance,
        )
        .map_err(Error::Kernel)?;
        for edge in &canonical.edges {
            let (start, end, start_id, end_id) = &endpoints[&edge.source_name];
            let original = if equal_bits(edge.start, *start) {
                Some(start_id)
            } else if equal_bits(edge.start, *end) {
                Some(end_id)
            } else {
                None
            };
            if let Some(original) = original {
                start_vertices.insert(edge.source_name.clone(), original.clone());
            }
        }
        Ok::<_, Error>(canonical)
    };
    let outer = build(face.outer_loop, true)?;
    let holes = face
        .inner_loops
        .iter()
        .map(|id| build(*id, false))
        .collect::<Result<_, _>>()?;
    Ok(PreparedFace {
        region: ExactProfileRegion {
            source_name: source.faces[face_id.0].id.clone(),
            outer,
            holes,
        },
        plane: frame,
        start_vertices,
    })
}

fn equal_bits(first: XYZ<f32>, second: XYZ<f32>) -> bool {
    validate::point(first).map(f32::to_bits) == validate::point(second).map(f32::to_bits)
}
