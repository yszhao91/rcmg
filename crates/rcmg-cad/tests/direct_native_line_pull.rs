//! 公共作者闭圈→原推拉→Source serde重开→新面续线；不冒称普通App或整XDM Writer验收。
#![cfg(feature = "std")]
use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
use rcmg_cad::api::modeling::direct::*;

fn allocate(serial: &mut usize) -> impl FnMut() -> String + '_ {
    move || {
        *serial += 1;
        format!("native_pipeline_{serial}")
    }
}
fn stroke(
    source: &DirectBodySource,
    plane: DirectBodyPlane,
    a: [f32; 2],
    b: [f32; 2],
    serial: &mut usize,
) -> DirectBodyLineChange {
    let before = source.clone();
    let result = insert_planar_root_line(
        source,
        DirectBodyRootLineRequest {
            plane,
            start: a,
            end: b,
            endpoint_vertices: [None, None],
        },
        Default::default(),
        &mut allocate(serial),
    )
    .unwrap();
    assert_eq!(source, &before);
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("必须真实提交一笔")
    };
    change.source.to_brep().unwrap();
    assert_eq!(
        change.source.version,
        NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION
    );
    *change
}
fn reopen(source: &DirectBodySource) -> DirectBodySource {
    let bytes = serde_json::to_vec(source).unwrap();
    let read: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(&read, source);
    read.to_brep().unwrap();
    read
}
#[test]
fn new_native_loop_pulls_reopens_and_draws_on_the_real_new_cap_in_xy_and_oblique_frames() {
    for (plane, scale) in [
        (
            DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            1.,
        ),
        (
            DirectBodyPlane {
                origin: [3., 5., 7.],
                u_axis: [1., 0., 0.5],
                v_axis: [0., 1., 0.25],
            },
            1.3125_f64.sqrt(),
        ),
    ] {
        let mut serial = 0;
        let mut source = DirectBodySource::from_brep_with_roots(
            &rcmg_topo::BRepTopology::new(),
            1e-5,
            &[],
            &mut || panic!("合法空作者不分配身份"),
        )
        .unwrap();
        let points = [[0.3, 0.7], [2.3, 0.7], [2.3, 1.7], [0.3, 1.7], [0.3, 0.7]];
        for pair in points.windows(2) {
            source = reopen(&stroke(&source, plane, pair[0], pair[1], &mut serial).source);
        }
        assert_eq!(
            (
                source.vertices.len(),
                source.edges.len(),
                source.faces.len()
            ),
            (4, 4, 1)
        );
        let old = source.clone();
        let pulled =
            pull_direct_body_face(&source, &source.faces[0].id, 2., &mut allocate(&mut serial))
                .unwrap();
        assert_eq!(source, old);
        assert_eq!(
            pulled.source.version,
            NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION
        );
        assert_eq!(pulled.source.solids.len(), 1);
        let [cap]: [String; 1] = pulled.primary_faces.try_into().unwrap();
        let reopened = reopen(&pulled.source);
        let decoded = reopened.to_brep().unwrap();
        let cap_id = rcmg_topo::FaceId(decoded.index[&cap].index);
        let area =
            measure_face_area(&decoded.topology, cap_id, ExactFaceAreaOptions::default()).unwrap();
        assert!((area - 2. * scale).abs() < 2e-5, "{area} != {}", 2. * scale);
        let audit = rcmg_cad::api::analysis::diagnostics::audit_exact_solid(
            &decoded.topology,
            rcmg_cad::api::analysis::diagnostics::ExactSolidAuditOptions::for_feature_result(
                &decoded.topology,
            ),
        );
        assert!(audit.is_valid(), "{:?}", audit.issues);
        assert!((audit.mass_properties.unwrap().volume - 4. * scale).abs() < 4e-5);
        let scope = reopened
            .planar_face_line_scope(&cap, Default::default())
            .unwrap();
        let low = core::array::from_fn::<_, 2, _>(|axis| {
            scope
                .vertices
                .iter()
                .map(|v| v.source_uv[axis])
                .fold(f32::INFINITY, f32::min)
        });
        let high = core::array::from_fn::<_, 2, _>(|axis| {
            scope
                .vertices
                .iter()
                .map(|v| v.source_uv[axis])
                .fold(f32::NEG_INFINITY, f32::max)
        });
        let a = core::array::from_fn(|axis| {
            low[axis] + (high[axis] - low[axis]) * if axis == 0 { 0.25 } else { 0.5 }
        });
        let b = core::array::from_fn(|axis| {
            low[axis] + (high[axis] - low[axis]) * if axis == 0 { 0.75 } else { 0.5 }
        });
        let result = insert_planar_face_line(
            &reopened,
            &cap,
            a,
            b,
            Default::default(),
            &mut allocate(&mut serial),
        )
        .unwrap();
        let DirectBodyLineEditResult::Changed(result) = result else {
            panic!()
        };
        assert_eq!(result.source.solids, reopened.solids);
        assert_eq!(result.source.faces, reopened.faces);
        for v in &reopened.vertices {
            assert_eq!(
                result.source.vertices.iter().find(|n| n.id == v.id),
                Some(v)
            );
        }
        for e in &reopened.edges {
            assert_eq!(result.source.edges.iter().find(|n| n.id == e.id), Some(e));
        }
        let final_read = reopen(&result.source);
        let facts = final_read
            .planar_face_line_scope(&cap, Default::default())
            .unwrap();
        for (id, uv) in result.endpoint_vertices.iter().zip([a, b]) {
            let actual = facts.vertices.iter().find(|v| &v.vertex_id == id).unwrap();
            assert_eq!(actual.source_uv, uv);
        }
        assert_eq!(reopened, pulled.source);
    }
}

#[test]
fn old_plane_support_id_is_in_the_original_global_allocator_no_reuse_set() {
    let plane = DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    };
    let seed = DirectBodySource::from_brep_with_roots(
        &rcmg_topo::BRepTopology::new(),
        1e-5,
        &[],
        &mut || panic!(),
    )
    .unwrap();
    let source = stroke(&seed, plane, [0., 0.], [1., 0.], &mut 0).source;
    let snapshot = source.clone();
    let old_plane = source.plane_supports.as_ref().unwrap()[0].id.clone();
    let mut calls = 0;
    let error = insert_planar_root_line(
        &source,
        DirectBodyRootLineRequest {
            plane,
            start: [1., 0.],
            end: [2., 0.],
            endpoint_vertices: [Some(&source.edges[0].end_vertex), None],
        },
        Default::default(),
        &mut || {
            calls += 1;
            old_plane.clone()
        },
    )
    .unwrap_err();
    assert!(matches!(error,DirectBodyLineError::Source(error)
        if matches!(*error,DirectBodySourceError::InvalidStableId(ref id) if *id==old_plane)));
    assert_eq!(calls, 1);
    assert_eq!(source, snapshot);
}
