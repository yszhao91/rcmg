use super::super::{
    ANALYTIC_DIRECT_BODY_SOURCE_VERSION, DirectBodyEdgeGeometry, DirectBodyFaceSurface,
    DirectBodyLineBudget, DirectBodyLineEditResult, DirectBodyPCurveGeometry, extrude_open_face,
    insert_planar_face_line,
};
use super::*;
fn allocate() -> impl FnMut() -> String {
    let mut n = 0;
    move || {
        n += 1;
        format!("circle-{n}")
    }
}
fn request() -> PlanarCircleRequest {
    PlanarCircleRequest {
        plane: super::super::DirectBodyPlane {
            origin: [0.; 3],
            u_axis: [1., 0., 0.],
            v_axis: [0., 1., 0.],
        },
        center: [0.; 2],
        radius: 2.,
        tolerance: 1e-5,
    }
}
#[test]
fn exact_circle_has_one_shared_support_and_no_polygon_author() {
    let source = create_planar_circle(request(), &mut allocate()).unwrap();
    assert_eq!(source.version, ANALYTIC_DIRECT_BODY_SOURCE_VERSION);
    assert_eq!(source.edges.len(), 4);
    let definitions = source.analytic_curves.as_ref().unwrap();
    assert_eq!(definitions.len(), 1);
    let support = &definitions[0];
    assert_eq!(support.radius, 2.);
    assert_eq!(support.center, [0.; 3]);
    assert!(source.edges.iter().all(|e|matches!(&e.geometry,DirectBodyEdgeGeometry::CircularArc {curve_id} if curve_id==&support.id)));
    assert!(
        source
            .pcurves
            .iter()
            .all(|p| matches!(p.geometry, DirectBodyPCurveGeometry::NativePlanarProjection))
    );
    let decoded = source.to_brep().unwrap();
    let area = crate::exact_face_area::measure_face_area(
        &decoded.topology,
        rcmg_topo::FaceId(0),
        crate::exact_face_area::ExactFaceAreaOptions {
            boundary_tolerance: 1e-5,
            ..Default::default()
        },
    )
    .unwrap();
    assert!((area - core::f64::consts::PI * 4.).abs() < 1e-3);
}
#[test]
fn circle_first_pull_retains_real_arc_walls_then_cap_line_preserves_shared_support() {
    let mut allocator = allocate();
    let source = create_planar_circle(request(), &mut allocator).unwrap();
    let pulled = extrude_open_face(&source, &source.faces[0].id, 3., &mut allocator).unwrap();
    assert_eq!(pulled.source.version, 3);
    assert_eq!(
        pulled
            .source
            .faces
            .iter()
            .filter(|f| matches!(f.surface, DirectBodyFaceSurface::CurveExtrusion { .. }))
            .count(),
        1
    );
    assert_eq!(
        (
            pulled.source.vertices.len(),
            pulled.source.edges.len(),
            pulled.source.faces.len()
        ),
        (8, 9, 3)
    );
    pulled.source.to_brep().unwrap();
    let before = pulled.source.clone();
    let support = before.analytic_curves.clone();
    let change = insert_planar_face_line(
        &before,
        &pulled.primary_face,
        [-0.5, 0.],
        [0.5, 0.],
        DirectBodyLineBudget::default(),
        &mut allocator,
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = change else {
        panic!("cap Line必须实际修改同一v3源")
    };
    assert_eq!(change.source.analytic_curves, support);
    assert_eq!(change.source.solids.len(), 1);
    for old in &before.edges {
        assert_eq!(
            change.source.edges.iter().find(|edge| edge.id == old.id),
            Some(old)
        );
    }
    assert_eq!(before, pulled.source);
    change.source.to_brep().unwrap();
}
#[test]
fn invalid_circle_or_allocator_never_publishes_partial_source() {
    for radius in [0., -1., f32::NAN, f32::INFINITY] {
        let mut r = request();
        r.radius = radius;
        assert!(create_planar_circle(r, &mut || panic!("坏输入不申请ID")).is_err());
    }
    let mut calls = 0;
    assert!(
        create_planar_circle(request(), &mut || {
            calls += 1;
            "duplicate".into()
        })
        .is_err()
    );
    assert_eq!(calls, 2);
}

#[cfg(feature = "std")]
mod wire;

#[test]
fn native_affine_plane_keeps_center_uv_and_physical_circle_radius() {
    let mut r = request();
    r.plane = super::super::DirectBodyPlane {
        origin: [10., 20., 30.],
        u_axis: [2., 0., 0.],
        v_axis: [1., 3., 0.],
    };
    r.center = [1., 2.];
    let plane = r.plane;
    let source = create_planar_circle(r, &mut allocate()).unwrap();
    assert_eq!(source.faces[0].plane(), Some(&plane));
    let support = &source.analytic_curves.as_ref().unwrap()[0];
    assert_eq!(support.center, [14., 26., 30.]);
    assert_eq!(support.radius, 2.);
    assert_eq!(source.vertices[0].position, [16., 26., 30.]);
    let decoded = source.to_brep().unwrap();
    let area = crate::exact_face_area::measure_face_area(
        &decoded.topology,
        rcmg_topo::FaceId(0),
        crate::exact_face_area::ExactFaceAreaOptions {
            boundary_tolerance: 1e-5,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        (area - core::f64::consts::PI * 4.).abs() < 1e-3,
        "不能按U/V长度把真圆变为Ellipse"
    );
}
#[test]
fn negative_circle_first_pull_has_positive_real_solid_and_late_ids_do_not_change_old_source() {
    let mut allocator = allocate();
    let source = create_planar_circle(request(), &mut allocator).unwrap();
    let before = source.clone();
    let result = extrude_open_face(&source, &source.faces[0].id, -3., &mut allocator).unwrap();
    assert_eq!(result.source.solids.len(), 1);
    let decoded = result.source.to_brep().unwrap();
    let report = crate::audit_exact_solid(
        &decoded.topology,
        crate::ExactSolidAuditOptions::for_feature_result(&decoded.topology),
    );
    assert!(report.is_valid(), "{:?}", report.issues);
    let mass = report.mass_properties.unwrap();
    assert!(mass.volume > 0. && mass.boundary_signed_volume > 0.);
    // 完整性快档只确证有限正体积；原质量误差目标另交同一公共积分器的质量查询档。
    let precise_mass = crate::api::analysis::measurement::compute_exact_mass_properties(
        &decoded.topology,
        crate::api::analysis::measurement::ExactMassPropertiesOptions::default(),
    )
    .unwrap();
    assert!(precise_mass.volume > 0. && precise_mass.boundary_signed_volume > 0.);
    assert!(
        (precise_mass.volume - core::f64::consts::PI * 4. * 3.).abs() < 1e-2,
        "负向圆柱质量查询误差超限：完整性快档={:?}；质量查询档={:?}",
        mass,
        precise_mass
    );
    let old = source.vertices[0].id.clone();
    assert!(extrude_open_face(&source, &source.faces[0].id, 3., &mut || old.clone()).is_err());
    assert_eq!(source, before);
    let previous_ids = crate::direct_body_source::index::all_ids(&source)
        .collect::<alloc::collections::BTreeSet<_>>();
    let expected = crate::direct_body_source::index::all_ids(&result.source)
        .filter(|id| !previous_ids.contains(id))
        .count();
    assert!(expected > 12, "真实拉伸模型须有原来要求的新增身份规模");
    let old_support = source.analytic_curves.as_ref().unwrap()[0].id.clone();
    let mut calls = 0;
    let result = extrude_open_face(&source, &source.faces[0].id, 3., &mut || {
        calls += 1;
        if calls == expected {
            old_support.clone()
        } else {
            format!("fresh-{calls}")
        }
    });
    assert!(matches!(result, Err(Error::InvalidStableId(id)) if id == old_support));
    assert_eq!(
        calls, expected,
        "须到真实最后一项外部持久分配才注入旧支撑ID，不能提前拒绝掩盖路径"
    );
    assert_eq!(source, before);
}

#[test]
fn circle_large_local_lengths_keep_real_seam_under_rotated_translated_plane() {
    for radius in [1., 100., 1000.] {
        let mut r = request();
        r.radius = radius;
        r.plane = super::super::DirectBodyPlane {
            origin: [32., -16., 8.],
            u_axis: [0., 1., 0.],
            v_axis: [0., 0., 1.],
        };
        let source = create_planar_circle(r, &mut allocate()).unwrap();
        let decoded = source.to_brep().unwrap();
        let first = &decoded.topology.edges[0];
        let last = decoded.topology.edges.last().unwrap();
        assert_eq!(first.start_vertex, last.end_vertex);
        assert_eq!(
            evaluate_curve(&first.curve, first.parameter_range.0),
            evaluate_curve(&last.curve, last.parameter_range.1)
        );
        assert_eq!(source.analytic_curves.as_ref().unwrap()[0].radius, radius);
        assert_eq!(source.vertices[0].position, [32., -16. + radius, 8.]);
    }
}

#[cfg(feature = "std")]
mod closed_pull;
