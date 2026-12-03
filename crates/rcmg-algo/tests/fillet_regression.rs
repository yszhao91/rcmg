//! 公共离散圆角的独立解析合同；恒半径圆弧必须满足半径、切点和末端切向。
use rcmg_algo::fillet::{FilletParams, fillet_edge, variable_radius_fillet};
use rcmg_core::XYZ;

const RADIUS: f64 = 0.2;
const TOLERANCE: f64 = 1e-12;

fn corner() -> [XYZ<f64>; 3] {
    [
        XYZ::new(-1.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ]
}

fn close(actual: XYZ<f64>, expected: XYZ<f64>) {
    assert!(
        (actual - expected).length() <= TOLERANCE,
        "actual={actual:?}, expected={expected:?}"
    );
}

#[test]
fn right_angle_fillet_matches_analytic_circle_and_tangent_points() {
    let [first, joint, last] = corner();
    let points = fillet_edge(first, joint, last, &FilletParams::constant(RADIUS, 16));
    assert_eq!(points.len(), 17);
    close(points[0], XYZ::new(-RADIUS, 0.0, 0.0));
    close(points[16], XYZ::new(0.0, RADIUS, 0.0));
    // 独立由两条坐标轴的等距切圆构造圆心，不复刻被测实现的角平分公式。
    let center = XYZ::new(-RADIUS, RADIUS, 0.0);
    for point in &points {
        assert!(((*point - center).length() - RADIUS).abs() <= TOLERANCE);
        assert!(point.z.abs() <= TOLERANCE);
        assert!(point.x >= -RADIUS - TOLERANCE && point.x <= TOLERANCE);
        assert!(point.y >= -TOLERANCE && point.y <= RADIUS + TOLERANCE);
    }
    close(
        points[8],
        XYZ::new(
            -RADIUS + RADIUS / 2.0_f64.sqrt(),
            RADIUS - RADIUS / 2.0_f64.sqrt(),
            0.0,
        ),
    );
}

#[test]
fn fillet_end_chords_approach_both_edge_tangents() {
    let [first, joint, last] = corner();
    let segments = 256;
    let points = fillet_edge(
        first,
        joint,
        last,
        &FilletParams::constant(RADIUS, segments),
    );
    let start = (points[1] - points[0]).normalize();
    let end = (points[segments] - points[segments - 1]).normalize();
    // 四分之一圆每段转角 π/(2N)，端段弦与切向夹角 π/(4N)。
    let expected_dot = (core::f64::consts::PI / (4.0 * segments as f64)).cos();
    assert!((start.dot(XYZ::new(1.0, 0.0, 0.0)) - expected_dot).abs() < 1e-10);
    assert!((end.dot(XYZ::new(0.0, 1.0, 0.0)) - expected_dot).abs() < 1e-10);
}

#[test]
fn circular_fillet_commutes_with_rigid_frame_change() {
    let [first, joint, last] = corner();
    // 正交循环换轴把 XY 平面移入 YZ 平面，再平移；没有依赖被测旋转函数。
    let rigid = |p: XYZ<f64>| XYZ::new(p.z + 3.0, p.x - 2.0, p.y + 7.0);
    let params = FilletParams::constant(RADIUS, 12);
    let base = fillet_edge(first, joint, last, &params);
    let moved = fillet_edge(rigid(first), rigid(joint), rigid(last), &params);
    assert_eq!(base.len(), moved.len());
    let center = rigid(XYZ::new(-RADIUS, RADIUS, 0.0));
    for (source, actual) in base.into_iter().zip(moved) {
        close(actual, rigid(source));
        assert!(((actual - center).length() - RADIUS).abs() <= TOLERANCE);
    }
}

#[test]
fn equal_variable_radii_reduce_to_a_complete_constant_radius_arc() {
    let [first, joint, last] = corner();
    let segments = 12;
    let points = variable_radius_fillet(first, joint, last, RADIUS, RADIUS, segments);
    assert_eq!(points.len(), segments + 1);
    close(points[0], XYZ::new(-RADIUS, 0.0, 0.0));
    close(points[segments], XYZ::new(0.0, RADIUS, 0.0));
    let center = XYZ::new(-RADIUS, RADIUS, 0.0);
    for (index, point) in points.iter().enumerate() {
        let angle = core::f64::consts::FRAC_PI_2 * index as f64 / segments as f64;
        close(
            *point,
            center + XYZ::new(RADIUS * angle.sin(), -RADIUS * angle.cos(), 0.0),
        );
    }
}
