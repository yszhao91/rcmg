//! 公共有理位置/微分核的尺度、符号和奇异位置合同。
use rcmg_core::XYZ;
use rcmg_surface::{
    NurbsSurface,
    nurbs_differential::{
        NurbsSurfaceDifferentialError as Error, evaluate_nurbs_surface_jet,
        evaluate_nurbs_surface_point,
    },
};
fn plane(size: f32, weight: f32) -> NurbsSurface {
    NurbsSurface::new_with_weights(
        vec![
            vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, size, 0.0)],
            vec![XYZ::new(size, 0.0, 0.0), XYZ::new(size, size, 0.0)],
        ],
        vec![vec![weight; 2]; 2],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
        1,
    )
}
#[test]
fn positive_weight_unit_and_spatial_unit_do_not_change_rational_rank() {
    for weight in [
        f32::from_bits(1),
        2.0_f32.powi(-120),
        1.0,
        2.0_f32.powi(120),
    ] {
        for size in [1e-12_f32, 1.0, 1e12] {
            let s = plane(size, weight);
            let j = evaluate_nurbs_surface_jet(&s, 0.25, 0.5).unwrap();
            assert_eq!(j.point, s.evaluate(0.25, 0.5));
            assert!((j.point / size - XYZ::new(0.25, 0.5, 0.0)).length() < 1e-6);
            assert!((j.derivative_u / size - XYZ::X).length() < 1e-6);
            assert!((j.derivative_v / size - XYZ::Y).length() < 1e-6);
            assert_eq!(j.normal, XYZ::Z);
        }
    }
}
#[test]
fn zero_negative_mixed_and_nonfinite_weights_do_not_enter_positive_rational_contract() {
    for weight in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let s = plane(1.0, weight);
        assert_eq!(
            evaluate_nurbs_surface_point(&s, 0.5, 0.5).unwrap_err(),
            Error::NonFiniteData
        );
        assert_eq!(
            evaluate_nurbs_surface_jet(&s, 0.5, 0.5).unwrap_err(),
            Error::NonFiniteData
        );
    }
    let mut s = plane(1.0, 1.0);
    s.weights[0][0] = -1.0;
    assert_eq!(
        evaluate_nurbs_surface_jet(&s, 0.5, 0.5).unwrap_err(),
        Error::NonFiniteData
    );
}
#[test]
fn singular_frame_still_has_a_valid_position() {
    let mut s = plane(1.0, 1.0);
    for row in &mut s.control_points {
        for p in row {
            p.y = 0.0;
        }
    }
    let p = evaluate_nurbs_surface_point(&s, 0.25, 0.75).unwrap();
    assert_eq!(p, XYZ::new(0.25, 0.0, 0.0));
    assert_eq!(s.evaluate(0.25, 0.75), p);
    assert_eq!(
        evaluate_nurbs_surface_jet(&s, 0.25, 0.75).unwrap_err(),
        Error::SingularFrame
    );
}
#[test]
fn legacy_position_checked_position_and_jet_share_bit_identical_rational_point() {
    let mut s = plane(1.0, 1.0);
    s.control_points = vec![
        vec![XYZ::new(0.1, 0.2, 0.1), XYZ::new(0.1, 2.7, 0.1)],
        vec![XYZ::new(1.3, 0.2, 0.1), XYZ::new(1.3, 2.7, 0.1)],
    ];
    s.weights = vec![vec![1.1, 2.3], vec![4.7, 7.9]];
    for u in [0.0, 0.125, 0.25, 0.5, 0.875, 1.0] {
        for v in [0.0, 0.25, 0.5, 1.0] {
            let p = s.evaluate(u, v);
            assert_eq!(p, evaluate_nurbs_surface_point(&s, u, v).unwrap());
            assert_eq!(p, evaluate_nurbs_surface_jet(&s, u, v).unwrap().point);
        }
    }
}
#[test]
fn rational_circular_jet_obeys_tangent_and_curvature_identities() {
    let w = std::f32::consts::FRAC_1_SQRT_2;
    let s = NurbsSurface::new_with_weights(
        vec![
            vec![XYZ::new(1.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 1.0)],
            vec![XYZ::new(1.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 1.0)],
            vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 1.0, 1.0)],
        ],
        vec![vec![1.0; 2], vec![w; 2], vec![1.0; 2]],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        2,
        1,
    );
    for u in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let j = evaluate_nurbs_surface_jet(&s, u, 0.3).unwrap();
        let radial = XYZ::new(j.point.x, j.point.y, 0.0);
        assert!((radial.length_squared() - 1.0).abs() < 1e-6);
        assert!(radial.dot(j.derivative_u).abs() < 1e-6);
        assert!((radial.dot(j.derivative_uu) + j.derivative_u.length_squared()).abs() < 3e-6);
        assert!((j.normal - radial).length() < 1e-6);
        assert_eq!(j.derivative_v, XYZ::Z);
        assert!(j.derivative_uv.length() < 1e-6);
        assert!(j.derivative_vv.length() < 1e-6);
    }
}
