//! 严格来源边界统一用于面/线；默认Metric、原端口、方向和Stopped合同。
mod fixture;
use super::{
    TessellationOptions, TessellationWorkError, tessellate_brep, tessellate_brep_with_boundary,
    tessellate_brep_with_work_and_boundary, tessellate_edge, tessellate_edge_with_boundary,
};
use crate::{CurveGeometry, EdgeOrientation, FaceOrientation, SurfaceGeometry};
use alloc::{collections::BTreeSet, format, vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_mesh::{CertifiedF32Boundary, MetricBoundary};
fn options() -> TessellationOptions {
    TessellationOptions::for_viewport_extent(4.4999995)
}
fn bits(p: XYZ<f32>) -> [u32; 3] {
    [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]
}

#[test]
fn actual_four_ports_survive_metric_four_to_two_collapse() {
    let body = fixture::topology();
    assert!(tessellate_brep(&body, options()).is_err());
    let strict = tessellate_brep_with_boundary::<CertifiedF32Boundary>(&body, options()).unwrap();
    assert_eq!(strict.triangles.len(), 2);
    assert!(
        strict
            .triangle_edge_sources
            .iter()
            .all(|source| { source.triangle_index < strict.triangles.len() && source.side < 3 })
    );
    let mut sourced_edges = strict
        .triangle_edge_sources
        .iter()
        .map(|source| source.edge_id)
        .collect::<Vec<_>>();
    sourced_edges.sort_unstable();
    sourced_edges.dedup();
    assert_eq!(
        sourced_edges,
        body.edges.iter().map(|edge| edge.id).collect::<Vec<_>>()
    );
    let expected = body
        .vertices
        .iter()
        .map(|v| bits(v.point))
        .collect::<BTreeSet<_>>();
    assert_eq!(
        strict
            .vertices
            .iter()
            .map(|p| bits(*p))
            .collect::<BTreeSet<_>>(),
        expected
    );
    let edge = &body.edges[0];
    let original = tessellate_edge(&body, edge.id, options()).unwrap();
    let exact =
        tessellate_edge_with_boundary::<CertifiedF32Boundary>(&body, edge.id, options()).unwrap();
    assert_ne!(
        bits(original[0]),
        bits(body.vertices[edge.start_vertex.0].point)
    );
    assert_eq!(
        exact,
        vec![
            body.vertices[edge.start_vertex.0].point,
            body.vertices[edge.end_vertex.0].point
        ]
    );
    assert_eq!(
        edge.parameter_range,
        (f32::from_bits(1056964615), f32::from_bits(1056964616))
    );
}

#[test]
fn mirrored_skew_loop_and_face_sense_keep_world_boundary_orientation() {
    for u in [
        XYZ::new(1., 0., 0.),
        XYZ::new(-1., 0., 0.),
        XYZ::new(2., 0., 0.),
        XYZ::new(-2., 0., 0.),
    ] {
        for reversed_loop in [false, true] {
            for reversed_face in [false, true] {
                let mut body = fixture::topology();
                let SurfaceGeometry::Plane(plane) = &mut body.faces[0].surface else {
                    panic!()
                };
                plane.u_axis = u;
                plane.v_axis = if u.x.abs() == 2. {
                    XYZ::new(0.25, 1., 0.)
                } else {
                    XYZ::new(0., 1., 0.)
                };
                if reversed_loop {
                    body.loops[0].edges.reverse();
                    for edge in &mut body.loops[0].edges {
                        edge.orientation = match edge.orientation {
                            EdgeOrientation::Forward => EdgeOrientation::Reversed,
                            EdgeOrientation::Reversed => EdgeOrientation::Forward,
                        };
                    }
                }
                if reversed_face {
                    body.faces[0].orientation = FaceOrientation::Reversed;
                }
                let mesh = tessellate_brep_with_boundary::<CertifiedF32Boundary>(&body, options())
                    .unwrap();
                assert_eq!(mesh.triangles.len(), 2);
                let mut sourced_edges = mesh
                    .triangle_edge_sources
                    .iter()
                    .map(|source| source.edge_id)
                    .collect::<Vec<_>>();
                sourced_edges.sort_unstable();
                sourced_edges.dedup();
                assert_eq!(
                    sourced_edges,
                    body.edges.iter().map(|edge| edge.id).collect::<Vec<_>>()
                );
                for triangle in mesh.triangles {
                    let p = triangle.map(|i| {
                        let p = mesh.vertices[i];
                        XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z))
                    });
                    let world_z = (p[1] - p[0]).cross(p[2] - p[0]).z;
                    assert_ne!(world_z, 0.);
                    assert_eq!(world_z > 0., !(reversed_loop ^ reversed_face));
                }
            }
        }
    }
}

#[test]
fn equal_coordinates_do_not_repair_a_foreign_vertex_port() {
    let mut body = fixture::topology();
    let old = body.edges[0].end_vertex;
    let duplicate = body.add_vertex(body.vertices[old.0].point);
    body.edges[0].end_vertex = duplicate;
    assert!(tessellate_brep_with_boundary::<CertifiedF32Boundary>(&body, options()).is_err());
    let mut zero = fixture::topology();
    zero.edges[0].end_vertex = zero.edges[0].start_vertex;
    assert!(
        tessellate_edge_with_boundary::<CertifiedF32Boundary>(&zero, zero.edges[0].id, options())
            .is_err()
    );
}

#[test]
fn arc_keeps_metric_sampling_and_has_no_strict_line_eligibility() {
    let mut body = fixture::topology();
    let edge = body.edges[0].id;
    body.edges[0].curve = CurveGeometry::Arc {
        center: XYZ::new(0., 0., 0.),
        radius: 1.,
        start_angle: 0.,
        end_angle: core::f32::consts::FRAC_PI_2,
    };
    body.edges[0].parameter_range = (0., core::f32::consts::FRAC_PI_2);
    let legacy = tessellate_edge(&body, edge, options()).unwrap();
    let metric = tessellate_edge_with_boundary::<MetricBoundary>(&body, edge, options()).unwrap();
    assert!(legacy.len() > 2);
    assert_eq!(
        legacy.iter().map(|p| bits(*p)).collect::<Vec<_>>(),
        metric.iter().map(|p| bits(*p)).collect::<Vec<_>>()
    );
    assert!(tessellate_edge_with_boundary::<CertifiedF32Boundary>(&body, edge, options()).is_err());
    assert!(tessellate_brep_with_boundary::<CertifiedF32Boundary>(&body, options()).is_err());
}

#[test]
fn stopped_scans_ports_samples_and_mesh_keep_cause_without_retry() {
    let body = fixture::topology();
    let before = format!("{body:?}");
    let mut amounts = Vec::new();
    tessellate_brep_with_work_and_boundary::<CertifiedF32Boundary, _>(&body, options(), &mut |n| {
        amounts.push(n);
        Ok::<(), ()>(())
    })
    .unwrap();
    let port = body.edges.len() + body.faces.len() + 1;
    let mesh = amounts.iter().position(|n| *n == 4).unwrap() + 1;
    for at in [0, port, port + 2, mesh] {
        let mut calls = 0;
        let error = tessellate_brep_with_work_and_boundary::<CertifiedF32Boundary, _>(
            &body,
            options(),
            &mut |_| {
                let now = calls;
                calls += 1;
                if now == at { Err(83_u8) } else { Ok(()) }
            },
        )
        .unwrap_err();
        assert_eq!(calls, at + 1);
        let TessellationWorkError::Stopped { face_id, cause } = error else {
            panic!()
        };
        assert_eq!(cause, 83);
        assert_eq!(face_id.is_some(), at != 0);
    }
    assert_eq!(format!("{body:?}"), before);
}

#[test]
fn public_loop_boundary_reuses_exact_ports_and_propagates_one_stop() {
    let body = fixture::topology();
    let id = body.faces[0].outer_loop;
    let mut work = |_| Ok::<(), &str>(());
    let points = super::tessellate_loop_with_work_and_boundary::<CertifiedF32Boundary, _>(
        &body,
        id,
        options(),
        &mut work,
    )
    .unwrap();
    assert_eq!(points.len(), body.loops[id.0].edges.len());
    for (p, usage) in points.iter().zip(&body.loops[id.0].edges) {
        let edge = &body.edges[usage.edge_id.0];
        let v = if usage.orientation == EdgeOrientation::Reversed {
            edge.end_vertex
        } else {
            edge.start_vertex
        };
        assert_eq!(bits(*p), bits(body.vertices[v.0].point));
    }
    let mut calls = 0;
    let error = super::tessellate_loop_with_work_and_boundary::<CertifiedF32Boundary, _>(
        &body,
        id,
        options(),
        &mut |_| {
            calls += 1;
            Err("halt")
        },
    )
    .unwrap_err();
    assert_eq!(
        error,
        TessellationWorkError::Stopped {
            face_id: None,
            cause: "halt"
        }
    );
    assert_eq!(calls, 1);
}
