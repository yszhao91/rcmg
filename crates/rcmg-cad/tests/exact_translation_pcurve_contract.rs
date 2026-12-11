//! 平移不得降低解析pcurve阶次；同一原型复制后必须仍能进入真实解析布尔。
use rcmg_cad::api::{analysis::measurement::*, kernel::boolean::*, modeling::primitives::*};
use rcmg_cad::{ExactRigidTransform, try_transform_brep_rigid};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, SurfaceGeometry};
fn cylinder() -> BRepTopology {
    ExactPrimitiveFactory::cylinder(
        XYZ::new(0., 0., -0.2),
        XYZ::new(0., 0., 1.),
        0.2,
        0.6,
        ExactPrimitiveOptions::default(),
    )
    .unwrap()
}
fn moved(source: &BRepTopology, offset: XYZ<f32>) -> BRepTopology {
    try_transform_brep_rigid(
        source,
        ExactRigidTransform::new(offset, [0., 0., 0., 1.]).unwrap(),
        1e-6,
    )
    .unwrap()
}
#[test]
fn translation_and_identity_keep_native_pcurves_and_source_identity() {
    let original = cylinder();
    let curves = original.pcurves.clone();
    let points = original
        .vertices
        .iter()
        .map(|v| v.point)
        .collect::<Vec<_>>();
    for delta in [
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 1., 0.),
        XYZ::new(-4., 3., 2.),
    ] {
        let copy = moved(&original, delta);
        copy.validate().unwrap();
        assert_eq!(
            copy.pcurves, curves,
            "UV chart does not change under translation"
        );
        for (before, after) in original.vertices.iter().zip(&copy.vertices) {
            assert_eq!(before.id, after.id);
            assert!((after.point - before.point - delta).length() < 1e-6);
        }
    }
    assert_eq!(original.pcurves, curves);
    assert_eq!(
        original
            .vertices
            .iter()
            .map(|v| v.point)
            .collect::<Vec<_>>(),
        points
    );
}
#[test]
fn translated_cylinder_prototype_cuts_a_single_closed_periodic_hole() {
    let target = ExactPrimitiveFactory::cuboid(
        ExactPrimitiveFrame::from_xy(
            XYZ::new(0., 0., 0.),
            XYZ::new(1., 0., 0.),
            XYZ::new(0., 1., 0.),
        )
        .unwrap(),
        [2., 2., 0.2],
        ExactPrimitiveOptions::default(),
    )
    .unwrap();
    let tool = moved(&cylinder(), XYZ::new(1., 1., 0.));
    let result = execute_brep_boolean(
        &target,
        &tool,
        ExactBooleanOperation::Difference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .unwrap();
    result.topology.validate().unwrap();
    assert!(result.audit.is_some());
    assert_eq!(result.topology.solids.len(), 1);
    assert!(result.topology.shells[result.topology.solids[0].outer_shell.0].closed);
    assert_eq!(
        result
            .topology
            .faces
            .iter()
            .filter(|f| matches!(f.surface, SurfaceGeometry::Cylinder(_)))
            .count(),
        1
    );
    assert_eq!(
        result
            .topology
            .faces
            .iter()
            .map(|f| f.inner_loops.len())
            .sum::<usize>(),
        2
    );
    let mass =
        compute_exact_mass_properties(&result.topology, ExactMassPropertiesOptions::default())
            .unwrap();
    let expected = 0.8 - core::f64::consts::PI * 0.2_f64.powi(2) * 0.2;
    assert!(
        (mass.volume - expected).abs() < 1e-4,
        "boundary mass {} vs analytic {expected}",
        mass.volume
    );
}
