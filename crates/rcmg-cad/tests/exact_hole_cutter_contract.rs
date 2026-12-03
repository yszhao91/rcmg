//! 任意轴解析孔刀的闭合 BRep 合同。

use rcmg_cad::{HoleCutterKind, HoleCutterParams, build_exact_hole_cutter};
use rcmg_core::XYZ;

fn build(kind: HoleCutterKind, flat_end: bool, expected_bodies: usize) {
    let result = build_exact_hole_cutter(
        &HoleCutterParams {
            origin: XYZ::new(2.0, -3.0, 5.0),
            direction: XYZ::new(1.0, 2.0, 3.0),
            diameter: 6.0,
            depth: 20.0,
            tip_angle_degrees: 118.0,
            segments: 0,
            kind,
            flat_end,
        },
        1.0e-6,
    )
    .unwrap();
    result.topology.validate().unwrap();
    assert_eq!(result.body_count, expected_bodies);
    assert_eq!(result.topology.solids.len(), expected_bodies);
    assert!(
        result
            .topology
            .solids
            .iter()
            .all(|solid| result.topology.shells[solid.outer_shell.0].closed)
    );
}

#[test]
fn exact_simple_flat_hole_is_closed() {
    build(HoleCutterKind::Simple, true, 1)
}
#[test]
fn exact_simple_drill_tip_is_closed() {
    build(HoleCutterKind::Simple, false, 2)
}
#[test]
fn exact_counterbore_is_closed() {
    build(
        HoleCutterKind::Counterbore {
            diameter: 10.0,
            depth: 4.0,
        },
        true,
        2,
    )
}
#[test]
fn exact_countersink_is_closed() {
    build(
        HoleCutterKind::Countersink {
            diameter: 12.0,
            angle_degrees: 90.0,
        },
        true,
        2,
    )
}
