//! 只读资格与真实编辑复用同一准入；计时仅记录CPU证书成本，不代表App帧率。
use super::*;
use rcmg_core::XYZ;

#[test]
fn readonly_open_shell_pull_certificate_matches_real_face_direction_and_preserves_source() {
    let mut allocate = allocator();
    let initial = partition(&mut allocate);
    let decoded = initial.source.to_brep().unwrap();
    let target = FaceId(decoded.index[&initial.primary_face].index);
    assert!(certify_open_shell_face_pull(&decoded.topology, target, 1.0e-5).is_ok());
    assert!(certify_open_shell_face_pull(&decoded.topology, FaceId(usize::MAX), 1.0e-5).is_err());
    for tolerance in [0., -1., f32::NAN, f32::INFINITY] {
        assert!(certify_open_shell_face_pull(&decoded.topology, target, tolerance).is_err());
    }
    let mut unsupported = decoded.topology.clone();
    unsupported.edges[0].curve = rcmg_topo::CurveGeometry::Arc {
        center: XYZ::new(0., 0., 0.),
        radius: 1.,
        start_angle: 0.,
        end_angle: 1.,
    };
    assert!(matches!(
        certify_open_shell_face_pull(&unsupported, target, 1.0e-5),
        Err(DirectBodySourceError::UnsupportedGeometry(_))
    ));
    let mut unsupported = decoded.topology.clone();
    unsupported.faces[0].surface = rcmg_topo::SurfaceGeometry::CurveExtrusion {
        profile: unsupported.edges[0].curve.clone(),
        direction: XYZ::new(0., 0., 1.),
    };
    assert!(matches!(
        certify_open_shell_face_pull(&unsupported, target, 1.0e-5),
        Err(DirectBodySourceError::UnsupportedGeometry(_))
    ));
    let raised =
        pull_open_shell_face(&initial.source, &initial.primary_face, 1., &mut allocate).unwrap();
    let decoded = raised.source.to_brep().unwrap();
    let cap = FaceId(decoded.index[&raised.primary_face].index);
    assert!(certify_open_shell_face_pull(&decoded.topology, cap, 1.0e-5).is_ok());
    let wall = raised
        .source
        .faces
        .iter()
        .position(|face| normal(face).x.abs() < 0.5)
        .unwrap();
    assert!(certify_open_shell_face_pull(&decoded.topology, FaceId(wall), 1.0e-5).is_err());
    #[cfg(feature = "std")]
    {
        let before = raised.source.clone();
        let started = std::time::Instant::now();
        for _ in 0..1_000 {
            certify_open_shell_face_pull(std::hint::black_box(&decoded.topology), cap, 1.0e-5)
                .unwrap();
        }
        std::println!(
            "OPEN_PULL_CERTIFICATE_SAMPLE calls=1000 faces={} edges={} elapsed_us={}",
            decoded.topology.faces.len(),
            decoded.topology.edges.len(),
            started.elapsed().as_micros()
        );
        assert_eq!(before, raised.source);
    }
}

#[test]
fn readonly_certificate_refuses_total_boundary_pair_budget_before_expensive_domain_work() {
    let mut allocate = allocator();
    // 1100条精确Line构成的凸多边形，不把折线轮廓当精确圆。
    let outer = (0..1100)
        .map(|index| {
            let angle = f64::from(index) * core::f64::consts::TAU / 1100.;
            [
                (100. * libm::cos(angle)) as f32,
                (100. * libm::sin(angle)) as f32,
            ]
        })
        .collect::<Vec<_>>();
    let source = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &outer,
            holes: &[],
            tolerance: 1.0e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let split = imprint_planar_face(
        &source,
        &source.faces[0].id,
        &[[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]],
        &[],
        &mut allocate,
    )
    .unwrap();
    let decoded = split.source.to_brep().unwrap();
    let outside = split
        .source
        .faces
        .iter()
        .find(|face| face.id != split.primary_face)
        .unwrap();
    let at = FaceId(decoded.index[&outside.id].index);
    let selected_edges = decoded.topology.loops[decoded.topology.faces[at.0].outer_loop.0]
        .edges
        .len()
        + 4;
    assert_eq!(selected_edges, 1104);
    assert_eq!(selected_edges * (selected_edges + 4), 1_223_232);
    assert!(
        matches!(certify_open_shell_face_pull(&decoded.topology,at,1.0e-5),
        Err(DirectBodySourceError::OpenShellPullUnsupported(reason)) if reason.contains("1048576"))
    );
    let cap = FaceId(decoded.index[&split.primary_face].index);
    assert!(certify_open_shell_face_pull(&decoded.topology, cap, 1.0e-5).is_ok());
}
