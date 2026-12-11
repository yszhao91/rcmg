//! 窄而合法的交体不能因世界面积固定epsilon变成伪Z平面。
use rcmg_cad::api::{analysis::measurement::*, kernel::boolean::*, modeling::primitives::*};
use rcmg_core::XYZ;
fn box_at(x: f32) -> rcmg_topo::BRepTopology {
    ExactPrimitiveFactory::cuboid(
        ExactPrimitiveFrame::from_xy(
            XYZ::new(x, 0., 0.),
            XYZ::new(1., 0., 0.),
            XYZ::new(0., 1., 0.),
        )
        .unwrap(),
        [2., 2., 1.],
        ExactPrimitiveOptions::default(),
    )
    .unwrap()
}
#[test]
fn submillimeter_overlap_has_closed_nonzero_intersection() {
    for width in [1e-3_f32, 1e-4, 2e-5] {
        let right = 2. - width;
        let actual_width = 2_f64 - right as f64;
        let r = execute_brep_boolean(
            &box_at(0.),
            &box_at(right),
            ExactBooleanOperation::Intersection,
            ExactAnalyticBooleanPipelineOptions::default(),
        )
        .unwrap_or_else(|error| panic!("width={width}: {error:?}"));
        r.topology.validate().unwrap();
        assert!(r.audit.is_some());
        assert_eq!(r.topology.solids.len(), 1);
        let m = compute_exact_mass_properties(&r.topology, ExactMassPropertiesOptions::default())
            .unwrap();
        let expected = actual_width * 2.;
        assert!(
            (m.volume - expected).abs() < expected * 1e-5,
            "width {width}: {} != {expected}",
            m.volume
        );
    }
}

#[test]
fn translated_thin_overlap_preserves_convex_face_orientation() {
    let origin = 10000_f32;
    let scale = 0.7999793728231452_f64;
    let gap = -0.0027243118801736277_f64;
    let make = |x| {
        ExactPrimitiveFactory::cuboid(
            ExactPrimitiveFrame::from_xy(
                XYZ::new(x, 0., 0.),
                XYZ::new(1., 0., 0.),
                XYZ::new(0., 1., 0.),
            )
            .unwrap(),
            [(2. * scale) as f32, (2. * scale) as f32, scale as f32],
            ExactPrimitiveOptions::default(),
        )
        .unwrap()
    };
    let a = make(origin);
    let b = make((origin as f64 + 2. * scale + gap) as f32);
    let r = execute_brep_boolean(
        &a,
        &b,
        ExactBooleanOperation::Intersection,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .unwrap();
    r.topology.validate().unwrap();
    assert_eq!(r.topology.solids.len(), 1);
    let bounds = |t: &rcmg_topo::BRepTopology| {
        rcmg_geometry::AABB::from_points(&t.vertices.iter().map(|v| v.point).collect::<Vec<_>>())
    };
    let aa = bounds(&a);
    let bb = bounds(&b);
    let expected = (aa.max.x as f64 - bb.min.x as f64)
        * (aa.max.y as f64 - aa.min.y as f64)
        * (aa.max.z as f64 - aa.min.z as f64);
    let mass =
        compute_exact_mass_properties(&r.topology, ExactMassPropertiesOptions::default()).unwrap();
    assert!(
        (mass.volume - expected).abs() < expected * 1e-5,
        "{} vs {expected}",
        mass.volume
    );
}
