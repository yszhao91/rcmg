//! 多族曲线的演示作者数据；不包含求值、求导或拟合算法。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;

pub(in crate::cases) fn curve(
    family: &str,
    origin: f64,
    scale: f64,
    weight: f64,
) -> Result<ParametricCurve<f64>, String> {
    let center = XYZ::new(origin, 0.0, 0.0);
    let major = XYZ::new(scale, 0.0, 0.0);
    let minor = XYZ::new(0.0, scale, 0.0);
    let normal = XYZ::Z;
    let controls = vec![
        center,
        center + XYZ::new(scale, 2.0 * scale, 0.0),
        center + major * 2.0,
    ];
    Ok(match family {
        "line" => ParametricCurve::Line {
            start: center,
            end: center + major + minor,
        },
        "circle" => ParametricCurve::Circle {
            center,
            rim: center + major,
            normal,
        },
        "circular-arc" => ParametricCurve::CircularArc {
            center,
            start: center + major,
            end: center + minor,
            normal,
            clockwise: false,
        },
        "parabola" => ParametricCurve::Parabola {
            vertex: center,
            axis: minor,
            lateral: major,
            min_parameter: -1.0,
            max_parameter: 2.0,
        },
        "hyperbola" => ParametricCurve::Hyperbola {
            center,
            major,
            minor,
            branch: 1,
            min_parameter: -1.0,
            max_parameter: 1.0,
        },
        "rational-quadratic" => ParametricCurve::RationalQuadratic {
            start: controls[0],
            control: controls[1],
            end: controls[2],
            weight,
        },
        "ellipse" => ParametricCurve::Ellipse {
            center,
            major,
            minor: minor * 0.5,
        },
        "elliptic-arc" => ParametricCurve::EllipticArc {
            center,
            major,
            minor: minor * 0.5,
            start_angle: 0.1,
            end_angle: 2.3,
            clockwise: false,
        },
        "bezier" => ParametricCurve::Bezier {
            control_points: controls,
        },
        "bspline" => ParametricCurve::BSpline {
            degree: 2,
            control_points: controls,
            knots: vec![2.0, 2.0, 2.0, 5.0, 5.0, 5.0],
            weights: vec![1.0, weight, 1.0],
            closed: false,
        },
        _ => return Err("未知曲线族family".into()),
    })
}
