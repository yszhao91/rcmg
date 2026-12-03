//! 解析直交线重参的独立坐标oracle；不以端点近似替代一般曲线。
use super::*;
use crate::ExactLine;

#[test]
fn analytic_line_keeps_line_type_and_same_affine_parameters_in_both_directions() {
    let input = ExactIntersectionCurve3::Line(ExactLine {
        origin: XYZ::new(10.0, -4.0, 3.0),
        direction: XYZ::new(2.0, 3.0, -1.0),
    });
    for (range, expected) in [
        (
            (-2.0, 3.0),
            [
                [6.0, -10.0, 5.0],
                [8.5, -6.25, 3.75],
                [11.0, -2.5, 2.5],
                [16.0, 5.0, 0.0],
            ],
        ),
        (
            (3.0, -2.0),
            [
                [16.0, 5.0, 0.0],
                [13.5, 1.25, 1.25],
                [11.0, -2.5, 2.5],
                [6.0, -10.0, 5.0],
            ],
        ),
    ] {
        let (curve, parameters) = brep_curve(&input, range).unwrap();
        assert!(matches!(curve, CurveGeometry::Line { .. }));
        assert_eq!(parameters, (0.0, 1.0));
        for (parameter, expected) in [0.0, 0.25, 0.5, 1.0].into_iter().zip(expected) {
            let point = rcmg_topo::evaluate_curve(&curve, parameter);
            assert_eq!([point.x, point.y, point.z], expected);
        }
    }
    for range in [(0.0, 0.0), (f32::NAN, 1.0), (0.0, f32::INFINITY)] {
        assert!(brep_curve(&input, range).is_err());
    }
}
