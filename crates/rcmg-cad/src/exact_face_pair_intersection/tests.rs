use super::{
    ExactFacePairIntersectionOptions, ExactFacePairRelation, domain, intersect_analytic_face_pair,
};
use crate::{
    HoleCutterKind, HoleCutterParams, build_exact_hole_cutter,
    exact_primitives::{ExactPrimitiveFactory, ExactPrimitiveOptions},
};
use rcmg_core::XYZ;
use rcmg_topo::{PCurveDomainOptions, ParametricCurve2D, SurfaceGeometry};

#[test]
fn face_pair_domain_accepts_equivalent_periodic_pcurve_copies() {
    let mut cylinder = ExactPrimitiveFactory::cylinder(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        4.0,
        8.0,
        ExactPrimitiveOptions::default(),
    )
    .expect("圆柱测试体必须可构造");
    let face_id = cylinder
        .faces
        .iter()
        .find(|face| matches!(face.surface, SurfaceGeometry::Cylinder(_)))
        .map(|face| face.id)
        .expect("圆柱测试体必须包含周期侧面");
    let shifted = cylinder
        .pcurves
        .iter_mut()
        .find(|pcurve| pcurve.face_id == face_id && pcurve.edge_index == 1)
        .expect("周期侧面必须包含第二段 p-curve");
    match &mut shifted.curve {
        ParametricCurve2D::Line { origin, .. } => origin[0] += core::f32::consts::TAU,
        other => panic!("圆柱边界应使用仿射 p-curve，实际为 {other:?}"),
    }

    domain(&cylinder, face_id, PCurveDomainOptions::default())
        .expect("相差整周期的 p-curve 必须形成同一闭合参数域");
}

#[test]
fn planar_cap_and_through_cylinder_produce_a_closed_trimmed_circle() {
    let target = ExactPrimitiveFactory::cylinder(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        13.125,
        12.0,
        ExactPrimitiveOptions::default(),
    )
    .expect("目标圆柱必须可构造");
    let cutter = build_exact_hole_cutter(
        &HoleCutterParams {
            origin: XYZ::new(0.0, 0.0, -14.6),
            direction: XYZ::new(0.0, 0.0, 1.0),
            diameter: 14.0,
            depth: 41.2,
            tip_angle_degrees: 118.0,
            segments: 64,
            kind: HoleCutterKind::Simple,
            flat_end: true,
        },
        1.0e-5,
    )
    .expect("贯穿孔刀必须可构造");
    let tool = &cutter.bodies[0];
    let target_cap = target
        .faces
        .iter()
        .find(|face| {
            matches!(&face.surface, SurfaceGeometry::Plane(plane) if plane.origin.z.abs() <= 1.0e-6)
        })
        .map(|face| face.id)
        .expect("目标体必须包含底端面");
    let tool_side = tool
        .faces
        .iter()
        .find(|face| matches!(face.surface, SurfaceGeometry::Cylinder(_)))
        .map(|face| face.id)
        .expect("孔刀必须包含圆柱侧面");

    let result = intersect_analytic_face_pair(
        &target,
        target_cap,
        tool,
        tool_side,
        ExactFacePairIntersectionOptions::default(),
    )
    .expect("端面与贯穿圆柱必须可解析求交");

    assert_eq!(result.relation, ExactFacePairRelation::Transverse);
    assert_eq!(result.curves.len(), 1);
    assert!((result.curves[0].interval.end - result.curves[0].interval.start
        - core::f32::consts::TAU)
        .abs()
        <= 1.0e-4);
}
