//! 测试用原曲线；不作为另一套算法公开。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
#[allow(dead_code)]
pub fn curves() -> Vec<ParametricCurve<f64>> {
    let z = XYZ::ZERO;
    let x = XYZ::new(2.0, 0.0, 0.0);
    let y = XYZ::new(0.0, 1.0, 0.0);
    let n = XYZ::new(0.0, 0.0, 1.0);
    vec![
        ParametricCurve::Line { start: z, end: x },
        ParametricCurve::Circle {
            center: z,
            rim: x,
            normal: n,
        },
        ParametricCurve::CircularArc {
            center: z,
            start: x,
            end: XYZ::new(0.0, 2.0, 0.0),
            normal: n,
            clockwise: true,
        },
        ParametricCurve::Ellipse {
            center: z,
            major: x,
            minor: y,
        },
        ParametricCurve::EllipticArc {
            center: z,
            major: x,
            minor: y,
            start_angle: 0.2,
            end_angle: 2.3,
            clockwise: true,
        },
        ParametricCurve::Parabola {
            vertex: z,
            axis: y,
            lateral: x,
            min_parameter: -2.0,
            max_parameter: 3.0,
        },
        ParametricCurve::Hyperbola {
            center: z,
            major: x,
            minor: y,
            branch: -1,
            min_parameter: -0.7,
            max_parameter: 1.3,
        },
        ParametricCurve::Bezier {
            control_points: vec![z, XYZ::new(1.0, 3.0, 0.0), x],
        },
        ParametricCurve::RationalQuadratic {
            start: z,
            control: XYZ::new(1.0, 3.0, 0.0),
            end: x,
            weight: 0.3,
        },
        ParametricCurve::BSpline {
            degree: 2,
            control_points: vec![z, XYZ::new(1.0, 3.0, 0.0), x, XYZ::new(3.0, 1.0, 0.0)],
            knots: vec![2.0, 2.0, 2.0, 3.0, 4.0, 4.0, 4.0],
            weights: vec![1.0, 2.0, 0.5, 1.0],
            closed: false,
        },
    ]
}
