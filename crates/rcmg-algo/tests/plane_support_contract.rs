use rcmg_algo::boolean::{IntersectionCurve, intersect_faces};
use rcmg_core::XYZ;
use rcmg_geometry::Plane;

#[test]
fn face_support_intersection_is_an_infinite_line_not_a_fixed_segment() {
    let a = Plane::new(XYZ::new(3.0_f64, 0.0, 0.0), XYZ::X);
    let b = Plane::new(XYZ::new(0.0_f64, 0.0, 4.0), XYZ::Z);
    let result = intersect_faces(&a, &b).unwrap();
    assert_eq!(result.curves.len(), 1);
    let IntersectionCurve::Line(line) = &result.curves[0] else {
        panic!("无限支撑交线不得伪装有限线段");
    };
    for t in [-1e6, 1e6] {
        let p = line.point_at(t);
        assert_eq!(p.x, 3.0);
        assert_eq!(p.z, 4.0);
    }
}

#[test]
fn coincident_support_cannot_be_reported_as_empty_face_intersection() {
    let xy = Plane::<f64>::xy();
    assert!(
        intersect_faces(&xy, &xy).is_err(),
        "二维重合区域不可由当前曲线/点返回类型表达"
    );
    let parallel = Plane::new(XYZ::Z, XYZ::Z);
    assert!(intersect_faces(&xy, &parallel).unwrap().is_empty());
}
