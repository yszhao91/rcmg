//! CAD适配保留权威offset；独立于公共核的解析坐标检查。
use rcmg_cad::{ExactPlane, PlanePlaneIntersection, intersect_planes};
use rcmg_core::XYZ;

#[test]
fn cad_plane_offsets_remain_authoritative_and_accept_scaled_equations() {
    // 参考origin保留旧位置，模拟系数更新；实际方程2x=6、-4z=-16。
    let first = ExactPlane {
        origin: XYZ::ZERO,
        normal: XYZ::new(2.0, 0.0, 0.0),
        offset: 6.0,
    };
    let second = ExactPlane {
        origin: XYZ::ZERO,
        normal: XYZ::new(0.0, 0.0, -4.0),
        offset: -16.0,
    };
    let PlanePlaneIntersection::Line(line) = intersect_planes(first, second, 1e-6).unwrap() else {
        panic!("应为交线");
    };
    for t in [-10_000.0, 0.0, 10_000.0] {
        let p = line.point_at(t);
        assert_eq!(p.x, 3.0);
        assert_eq!(p.z, 4.0);
    }
    let shifted = ExactPlane {
        offset: 8.0,
        ..first
    };
    let PlanePlaneIntersection::Line(line) = intersect_planes(shifted, second, 1e-6).unwrap()
    else {
        panic!("应为交线");
    };
    assert_eq!(line.origin.x, 4.0);
    assert_eq!(line.origin.z, 4.0);
}

#[test]
fn cad_equation_relations_do_not_depend_on_stale_reference_origins() {
    let first = ExactPlane {
        origin: XYZ::ZERO,
        normal: XYZ::Z,
        offset: 2.0,
    };
    let same = ExactPlane {
        origin: XYZ::new(7.0, 8.0, 9.0),
        normal: -XYZ::Z,
        offset: -2.0,
    };
    assert_eq!(
        intersect_planes(first, same, 1e-6).unwrap(),
        PlanePlaneIntersection::Coincident
    );
    let disjoint = ExactPlane {
        offset: -3.0,
        ..same
    };
    assert_eq!(
        intersect_planes(first, disjoint, 1e-6).unwrap(),
        PlanePlaneIntersection::Parallel
    );
}
