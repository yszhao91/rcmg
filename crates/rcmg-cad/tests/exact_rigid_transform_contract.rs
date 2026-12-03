//! 精确 BRep 刚体变换的组合与逆变换合同。

use rcmg_cad::exact_rigid_transform::ExactRigidTransform;
use rcmg_core::XYZ;

fn close(left: XYZ<f32>, right: XYZ<f32>) {
    assert!(
        (left - right).length() <= 1.0e-5,
        "left={left:?}, right={right:?}"
    );
}

#[test]
fn composition_matches_sequential_point_and_vector_transform() {
    let first = ExactRigidTransform::new(
        XYZ::new(3.0, -2.0, 5.0),
        [0.0, 0.0, (0.25_f32).sqrt(), (0.75_f32).sqrt()],
    )
    .unwrap();
    let second = ExactRigidTransform::new(
        XYZ::new(-4.0, 1.0, 2.0),
        [(0.5_f32).sqrt(), 0.0, 0.0, (0.5_f32).sqrt()],
    )
    .unwrap();
    let combined = first.compose(second);
    let point = XYZ::new(1.25, -3.5, 0.75);
    let vector = XYZ::new(-2.0, 4.0, 1.0);
    close(combined.point(point), first.point(second.point(point)));
    close(combined.vector(vector), first.vector(second.vector(vector)));
}

#[test]
fn inverse_round_trips_points_vectors_and_composition() {
    let transform =
        ExactRigidTransform::new(XYZ::new(12.0, -7.0, 2.5), [0.2, -0.3, 0.4, 0.8]).unwrap();
    let inverse = transform.inverse();
    let point = XYZ::new(-6.0, 2.25, 9.0);
    let vector = XYZ::new(0.5, -1.0, 3.0);
    close(inverse.point(transform.point(point)), point);
    close(inverse.vector(transform.vector(vector)), vector);
    close(transform.compose(inverse).point(point), point);
    close(inverse.compose(transform).point(point), point);
}

#[test]
fn identity_is_neutral_for_composition() {
    let transform = ExactRigidTransform::new(
        XYZ::new(1.0, 2.0, 3.0),
        [0.0, (0.5_f32).sqrt(), 0.0, (0.5_f32).sqrt()],
    )
    .unwrap();
    let point = XYZ::new(4.0, 5.0, 6.0);
    close(
        ExactRigidTransform::identity()
            .compose(transform)
            .point(point),
        transform.point(point),
    );
    close(
        transform
            .compose(ExactRigidTransform::identity())
            .point(point),
        transform.point(point),
    );
}
