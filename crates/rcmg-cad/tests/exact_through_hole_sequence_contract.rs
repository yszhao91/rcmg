//! 连续通孔必须经过通用孔刀和精确布尔链，不能依赖原点、小半径或固定钻孔方向。

use rcmg_cad::api::kernel::boolean::{
    ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, execute_brep_boolean,
};
use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_cad::{HoleCutterKind, HoleCutterParams, build_exact_hole_cutter};
use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

fn plate() -> BRepTopology {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(-65.0, -55.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .unwrap();
    ExactPrimitiveFactory::cuboid(frame, [130.0, 110.0, 6.0], ExactPrimitiveOptions::default())
        .unwrap()
}

fn perforate(direction: f32) {
    let mut target = plate();
    let mut removed_volume = 0.0;
    let mut removed_moment = [0.0; 2];
    let mut radius_sum = 0.0;
    let holes = [
        (-30.0, 0.0, 26.0),
        (30.0, 0.0, 35.0),
        (-50.0, -40.0, 5.5),
        (0.0, -48.0, 5.5),
        (50.0, -40.0, 5.5),
        (50.0, 40.0, 5.5),
        (0.0, 48.0, 5.5),
        (-50.0, 40.0, 5.5),
    ];
    for (index, (x, y, diameter)) in holes.into_iter().enumerate() {
        let margin = diameter + 0.3;
        let origin_z = if direction > 0.0 {
            -margin
        } else {
            6.0 + margin
        };
        let cutter = build_exact_hole_cutter(
            &HoleCutterParams {
                origin: XYZ::new(x, y, origin_z),
                direction: XYZ::new(0.0, 0.0, direction),
                diameter,
                depth: 6.0 + margin * 2.0,
                tip_angle_degrees: 118.0,
                segments: 12,
                kind: HoleCutterKind::Simple,
                flat_end: true,
            },
            1.0e-6,
        )
        .unwrap();
        assert_eq!(cutter.bodies.len(), 1);
        let result = execute_brep_boolean(
            &target,
            &cutter.bodies[0],
            ExactBooleanOperation::Difference,
            ExactAnalyticBooleanPipelineOptions::default(),
        )
        .unwrap_or_else(|error| panic!("hole {} direction {direction}: {error}", index + 1));
        result.topology.validate().unwrap();
        assert_eq!(result.topology.solids.len(), 1);
        assert_eq!(result.topology.faces.len(), 7 + index);
        assert_eq!(
            result
                .topology
                .faces
                .iter()
                .filter(|face| face.inner_loops.len() == index + 1)
                .count(),
            2
        );
        assert!(
            result
                .face_sources
                .iter()
                .all(|sources| !sources.is_empty())
        );
        // 独立解析圆柱差集；复用本次已完成的审计积分，不能再网格化一遍。
        let radius = f64::from(diameter) * 0.5;
        let volume = core::f64::consts::PI * radius * radius * 6.0;
        removed_volume += volume;
        removed_moment[0] += volume * f64::from(x);
        removed_moment[1] += volume * f64::from(y);
        radius_sum += radius;
        let mass = result
            .audit
            .as_ref()
            .and_then(|audit| audit.mass_properties.as_ref())
            .expect("正常布尔结果必须保留真实质量审计");
        let expected_volume = 130.0 * 110.0 * 6.0 - removed_volume;
        // 圆周最大弦差δ造成的截面积误差≤2πrδ；另留原f32坐标积分的舍入余量。
        let volume_budget = 2.0 * core::f64::consts::PI * radius_sum * 1.0e-4 * 6.0
            + 64.0 * f64::from(f32::EPSILON) * 130.0 * 110.0 * 6.0;
        assert!(
            (mass.volume - expected_volume).abs() <= volume_budget,
            "hole {}: volume={} expected={expected_volume} budget={volume_budget}",
            index + 1,
            mass.volume,
        );
        assert!(mass.boundary_signed_volume > 0.0);
        let expected_center = [
            -removed_moment[0] / expected_volume,
            -removed_moment[1] / expected_volume,
            3.0,
        ];
        let center_budget = 130.0 * volume_budget / (expected_volume - volume_budget)
            + 64.0 * f64::from(f32::EPSILON) * 130.0;
        for (actual, expected) in [mass.centroid.x, mass.centroid.y, mass.centroid.z]
            .into_iter()
            .zip(expected_center)
        {
            assert!((actual - expected).abs() <= center_budget);
        }
        target = result.topology;
    }
}

#[test]
fn eight_through_holes_from_positive_side() {
    perforate(-1.0);
}

#[test]
fn eight_through_holes_from_negative_side() {
    perforate(1.0);
}
