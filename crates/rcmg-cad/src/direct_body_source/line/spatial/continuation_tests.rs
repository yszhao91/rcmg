//! 真圆柱母线续笔恢复Face参数，保原Vertex Key；不冒所有曲面/弦线支持。
use super::*;
use crate::direct_body_source::*;
use alloc::format;
use rcmg_topo::{ExactTopologyEntity, SurfaceGeometry};

fn fixture() -> (DirectBodySource, usize) {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/direct_line_spatial_circle_source.json"
    ))
    .unwrap();
    let decoded = source.to_brep().unwrap();
    let side = decoded
        .topology
        .faces
        .iter()
        .position(|f| matches!(f.surface, SurfaceGeometry::CurveExtrusion { .. }))
        .unwrap();
    (source, side)
}
fn face(source: &DirectBodySource, side: usize) -> DirectBodyElementRef {
    DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: source.faces[side].id.clone(),
    }
}
fn point(source: &DirectBodySource, side: usize, uv: [f32; 2]) -> [f32; 3] {
    let t = source.to_brep().unwrap().topology;
    let f = crate::api::kernel::surface::evaluate_surface_differential(
        &t.faces[side].surface,
        uv,
        crate::api::kernel::surface::ExactSurfaceDifferentialOptions::default(),
    )
    .unwrap();
    [f.point.x, f.point.y, f.point.z]
}
fn run(
    source: &DirectBodySource,
    points: [[f32; 3]; 2],
    refs: [Option<&DirectBodyElementRef>; 2],
    parameters: [Option<DirectBodySpatialLineParameter>; 2],
) -> DirectBodyLineChange {
    let mut n = crate::direct_body_source::index::all_ids(source).count();
    let result = insert_spatial_line(
        source,
        DirectBodySpatialLineRequest {
            points,
            endpoint_references: refs,
            endpoint_parameters: parameters,
            budget: Budget::default(),
        },
        &mut || {
            n += 1;
            format!("continuation_{n}")
        },
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("真实修改")
    };
    *change
}
fn first_at(u: f32) -> (DirectBodyLineChange, usize) {
    let (source, side) = fixture();
    let before = serde_json::to_vec(&source).unwrap();
    let uv = [0.25, 0.75].map(|v| [u, v]);
    let f = face(&source, side);
    let change = run(
        &source,
        uv.map(|p| point(&source, side, p)),
        [Some(&f), Some(&f)],
        uv.map(|p| Some(DirectBodySpatialLineParameter::Face(p))),
    );
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    super::tests::preserve(&source, &change.source);
    (change, side)
}
fn first() -> (DirectBodyLineChange, usize) {
    first_at(core::f32::consts::FRAC_PI_4)
}
fn assert_continuation(u: f32) {
    let (first, side) = first_at(u);
    let source = &first.source;
    let before = serde_json::to_vec(source).unwrap();
    let f = face(source, side);
    let vertex = DirectBodyElementRef {
        kind: DirectBodyElementKind::Vertex,
        id: first.endpoint_vertices[1].clone(),
    };
    let start = source
        .vertices
        .iter()
        .find(|v| v.id == vertex.id)
        .unwrap()
        .position;
    #[cfg(feature = "std")]
    {
        let t = source.to_brep().unwrap().topology;
        let recovered = crate::ExactAnalyticSurface::project_geometry(
            &t.faces[side].surface,
            XYZ::new(start[0], start[1], start[2]),
            source.tolerance,
        )
        .unwrap()
        .0;
        eprintln!(
            "XOR_CONTINUATION_NATIVE_U input_bits={} recovered_bits={} vertex_bits={:?}",
            u.to_bits(),
            recovered[0].to_bits(),
            start.map(f32::to_bits)
        );
    }
    let uv = [u, 1.0];
    let points = [start, point(source, side, uv)];
    let refs = [Some(&vertex), Some(&f)];
    let parameters = [None, Some(DirectBodySpatialLineParameter::Face(uv))];
    let change = run(source, points, refs, parameters);
    assert_eq!(serde_json::to_vec(source).unwrap(), before);
    assert_eq!(change.endpoint_vertices[0], vertex.id);
    assert_eq!(
        (change.source.vertices.len(), change.source.edges.len()),
        (source.vertices.len() + 1, source.edges.len() + 1)
    );
    assert_eq!(change.inserted_edges.len(), 1);
    assert!(change.evolution.modified.is_empty() && change.evolution.deleted.is_empty());
    assert_eq!(change.source.pcurves, source.pcurves);
    assert_eq!(change.source.version, source.version);
    assert_eq!(
        change.source.tolerance.to_bits(),
        source.tolerance.to_bits()
    );
    super::tests::preserve(source, &change.source);
    let roots = change.source.roots.as_ref().unwrap();
    let old = source.roots.as_ref().unwrap();
    assert_eq!(roots.len(), old.len() + 1);
    assert!(old.iter().all(|r| roots.contains(r)));
    assert!(
        roots
            .iter()
            .any(|r| r.kind == DirectBodyElementKind::Edge && r.id == change.inserted_edges[0])
    );
    assert!(
        roots
            .iter()
            .any(|r| r.kind == DirectBodyElementKind::Edge && r.id == first.inserted_edges[0])
    );
    assert!(matches!(
        insert_spatial_line(
            &change.source,
            DirectBodySpatialLineRequest {
                points,
                endpoint_references: refs,
                endpoint_parameters: parameters,
                budget: Budget::default(),
            },
            &mut || panic!("重复NoOp不分配")
        ),
        Ok(DirectBodyLineEditResult::NoOp)
    ));
}
#[test]
fn actual_motherline_vertex_continues_with_one_new_vertex_and_edge_and_keeps_all_old_rows() {
    assert_continuation(core::f32::consts::FRAC_PI_4);
}
#[test]
fn actual_non_sampled_u_vertex_continuation_keeps_key_native_and_all_old_rows() {
    assert_continuation(0.61);
}
#[test]
fn different_u_chord_and_wrong_vertex_key_still_reject_atomically_before_ids() {
    let (first, side) = first();
    let source = &first.source;
    let before = serde_json::to_vec(source).unwrap();
    let f = face(source, side);
    let vertex = DirectBodyElementRef {
        kind: DirectBodyElementKind::Vertex,
        id: first.endpoint_vertices[1].clone(),
    };
    let wrong = DirectBodyElementRef {
        kind: DirectBodyElementKind::Vertex,
        id: source.vertices[0].id.clone(),
    };
    let start = source
        .vertices
        .iter()
        .find(|v| v.id == vertex.id)
        .unwrap()
        .position;
    for bad_key in [false, true] {
        let uv = [
            if bad_key {
                core::f32::consts::FRAC_PI_4
            } else {
                core::f32::consts::FRAC_PI_3
            },
            1.0,
        ];
        let mut calls = 0;
        let result = insert_spatial_line(
            source,
            DirectBodySpatialLineRequest {
                points: [start, point(source, side, uv)],
                endpoint_references: [Some(if bad_key { &wrong } else { &vertex }), Some(&f)],
                endpoint_parameters: [None, Some(DirectBodySpatialLineParameter::Face(uv))],
                budget: Budget::default(),
            },
            &mut || {
                calls += 1;
                format!("bad_{calls}")
            },
        );
        assert!(if bad_key {
            matches!(result, Err(Error::UncertifiedJunction))
        } else {
            matches!(result, Err(Error::UnsupportedIntersection))
        });
        assert_eq!(calls, 0);
        assert_eq!(serde_json::to_vec(source).unwrap(), before);
    }
}
#[test]
fn two_real_face_candidates_are_not_resolved_by_first_face_order() {
    let (source, side) = fixture();
    let original = source.to_brep().unwrap().topology;
    let mut combined = original.clone();
    let map = crate::api::kernel::topology::append_brep(&mut combined, &original);
    let points = [0.75, 1.0].map(|v| point(&source, side, [core::f32::consts::FRAC_PI_4, v]));
    let vertices = points.map(|p| combined.add_vertex(XYZ::new(p[0], p[1], p[2])));
    let roots = [
        ExactTopologyEntity::Solid(0),
        ExactTopologyEntity::Solid(map.solids[0]),
        ExactTopologyEntity::Vertex(vertices[0]),
        ExactTopologyEntity::Vertex(vertices[1]),
    ];
    let mut n = 0;
    let source = DirectBodySource::from_analytic_brep(&combined, source.tolerance, &mut || {
        n += 1;
        format!("ambiguous_{n}")
    })
    .unwrap();
    let decoded = source.to_brep().unwrap();
    assert_eq!(decoded.roots.len(), roots.len());
    assert!(roots.iter().all(|r| decoded.roots.contains(r)));
    let refs = vertices.map(|v| DirectBodyElementRef {
        kind: DirectBodyElementKind::Vertex,
        id: source.vertices[v.0].id.clone(),
    });
    let before = serde_json::to_vec(&source).unwrap();
    let mut calls = 0;
    let result = insert_spatial_line(
        &source,
        DirectBodySpatialLineRequest {
            points,
            endpoint_references: [Some(&refs[0]), Some(&refs[1])],
            endpoint_parameters: [None; 2],
            budget: Budget::default(),
        },
        &mut || {
            calls += 1;
            format!("ambiguous_new_{calls}")
        },
    );
    assert!(matches!(result, Err(Error::UnsupportedIntersection)));
    assert_eq!(calls, 0);
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
}
