//! 通过原CAD公开入口核对路径阵列的实际位置与姿态，覆盖旧align标志无效缺陷。
use rcmg_cad::pattern::{PathPatternParams, path_pattern};
use rcmg_core::XYZ;

#[test]
fn local_x_alignment_uses_incoming_corner_and_preserves_translation_mode() {
    let mut params = PathPatternParams {
        count: 3,
        path: vec![
            XYZ::new(0., 0., 0.),
            XYZ::new(1., 0., 0.),
            XYZ::new(1., 1., 0.),
        ],
        align_to_path: true,
    };
    let points = path_pattern(&[XYZ::new(1., 0., 0.)], &params).unwrap();
    let expected = [
        XYZ::new(1., 0., 0.),
        XYZ::new(2., 0., 0.),
        XYZ::new(1., 2., 0.),
    ];
    for (actual, expected) in points.iter().zip(expected) {
        assert!((*actual - expected).length() < 1e-5);
    }
    params.align_to_path = false;
    assert_eq!(
        path_pattern(&[XYZ::new(1., 0., 0.)], &params).unwrap(),
        vec![
            XYZ::new(1., 0., 0.),
            XYZ::new(2., 0., 0.),
            XYZ::new(2., 1., 0.)
        ]
    );
}

#[test]
fn alignment_handles_reversal_spatial_slope_and_single_instance() {
    for direction in [XYZ::new(-2., 0., 0.), XYZ::new(0., 0., 2.)] {
        let params = PathPatternParams {
            count: 1,
            path: vec![XYZ::ZERO, direction],
            align_to_path: true,
        };
        let point = path_pattern(&[XYZ::new(1., 0., 0.)], &params).unwrap()[0];
        assert!((point - direction / 2.).length() < 1e-5);
    }
    let invalid = PathPatternParams {
        count: 2,
        path: vec![XYZ::ZERO, XYZ::ZERO],
        align_to_path: false,
    };
    assert!(path_pattern(&[XYZ::ZERO], &invalid).is_err());
}
