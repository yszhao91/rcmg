//! 十族曲线实际Owner求值与独立解析位置；同时核对作者/参数Jacobian和Hessian。
use rcmg_calculus::{SecondOrderDual64, evaluate_value_jacobian_hessians};
use rcmg_core::XYZ;
use rcmg_curve::{Curve, ParametricCurve};
use rcmg_traits::DifferentiableScalar;

const FAMILIES: [&str; 10] = [
    "line",
    "circle",
    "arc",
    "parabola",
    "hyperbola",
    "rational",
    "ellipse",
    "elliptic_arc",
    "bezier",
    "bspline",
];

fn curve<S: DifferentiableScalar>(family: &str, v: &[S]) -> ParametricCurve<S> {
    let z = S::constant(0.0);
    let o = XYZ::new(v[0].clone(), z.clone(), z.clone());
    let x = XYZ::new(v[1].clone(), z.clone(), z.clone());
    let y = XYZ::new(z.clone(), v[1].clone(), z.clone());
    let n = XYZ::new(z.clone(), z, S::constant(1.0));
    let controls = vec![
        o.clone(),
        o.clone() + x.clone() + y.clone() * S::constant(2.0),
        o.clone() + x.clone() * S::constant(2.0),
    ];
    match family {
        "line" => ParametricCurve::Line {
            start: o.clone(),
            end: o + x + y,
        },
        "circle" => ParametricCurve::Circle {
            center: o.clone(),
            rim: o + x,
            normal: n,
        },
        "arc" => ParametricCurve::CircularArc {
            center: o.clone(),
            start: o.clone() + x,
            end: o + y,
            normal: n,
            clockwise: false,
        },
        "parabola" => ParametricCurve::Parabola {
            vertex: o,
            axis: y,
            lateral: x,
            min_parameter: S::constant(-1.0),
            max_parameter: S::constant(2.0),
        },
        "hyperbola" => ParametricCurve::Hyperbola {
            center: o,
            major: x,
            minor: y,
            branch: 1,
            min_parameter: S::constant(-1.0),
            max_parameter: S::constant(1.0),
        },
        "rational" => ParametricCurve::RationalQuadratic {
            start: controls[0].clone(),
            control: controls[1].clone(),
            end: controls[2].clone(),
            weight: v[3].clone(),
        },
        "ellipse" => ParametricCurve::Ellipse {
            center: o,
            major: x,
            minor: y * S::constant(0.5),
        },
        "elliptic_arc" => ParametricCurve::EllipticArc {
            center: o,
            major: x,
            minor: y * S::constant(0.5),
            start_angle: S::constant(0.1),
            end_angle: S::constant(2.3),
            clockwise: false,
        },
        "bezier" => ParametricCurve::Bezier {
            control_points: controls,
        },
        "bspline" => ParametricCurve::BSpline {
            degree: 2,
            control_points: controls,
            knots: [2., 2., 2., 5., 5., 5.].map(S::constant).to_vec(),
            weights: vec![S::constant(1.0), v[3].clone(), S::constant(1.0)],
            closed: false,
        },
        _ => unreachable!(),
    }
}

// 只属于测试的解析坐标：不调用任何Curve、NURBS、基函数或Jet正文。
fn expected<S: DifferentiableScalar>(family: &str, v: &[S]) -> XYZ<S> {
    let t = v[2].clone();
    let (x, y) = match family {
        "line" => (t.clone(), t),
        "circle" => (t.clone().cos(), t.sin()),
        "arc" => {
            let a = t * S::constant(core::f64::consts::FRAC_PI_2);
            (a.clone().cos(), a.sin())
        }
        "parabola" => (t.clone(), t.clone() * t),
        "hyperbola" => (t.clone().cosh(), t.sinh()),
        "ellipse" => (t.clone().cos(), t.sin() * S::constant(0.5)),
        "elliptic_arc" => {
            let a = S::constant(0.1) + t * S::constant(2.2);
            (a.clone().cos(), a.sin() * S::constant(0.5))
        }
        "bezier" => (
            S::constant(2.0) * t.clone(),
            S::constant(4.0) * t.clone() * (S::constant(1.0) - t),
        ),
        "rational" | "bspline" => {
            let t = if family == "bspline" {
                (t - S::constant(2.0)) / S::constant(3.0)
            } else {
                t
            };
            let u = S::constant(1.0) - t.clone();
            let a = u.clone() * u.clone();
            let b = S::constant(2.0) * v[3].clone() * t.clone() * u;
            let c = t.clone() * t;
            let d = a + b.clone() + c.clone();
            (
                (b.clone() + S::constant(2.0) * c) / d.clone(),
                S::constant(2.0) * b / d,
            )
        }
        _ => unreachable!(),
    };
    XYZ::new(
        v[0].clone() + v[1].clone() * x,
        v[1].clone() * y,
        S::constant(0.0),
    )
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-10 * (1.0 + b.abs()), "{a:e} != {b:e}");
}

#[test]
fn ten_families_use_the_same_original_curve_with_noncopy_ad() {
    for family in FAMILIES {
        for fraction in [0.125, 0.37, 0.75] {
            let t = if family == "bspline" {
                2.0 + 3.0 * fraction
            } else {
                fraction
            };
            let input = [123.0, 2.0, t, 0.7];
            let actual = evaluate_value_jacobian_hessians(&input, |v| {
                let c = curve(family, v);
                let p = Curve::evaluate(&c, v[2].clone());
                vec![p.x, p.y, p.z]
            })
            .unwrap();
            let oracle = evaluate_value_jacobian_hessians(&input, |v| {
                let p = expected(family, v);
                vec![p.x, p.y, p.z]
            })
            .unwrap();
            let a = actual.jacobian.to_dense().unwrap();
            let b = oracle.jacobian.to_dense().unwrap();
            let jet = curve(family, &input).jet(t);
            for axis in 0..3 {
                close(actual.values[axis], oracle.values[axis]);
                let h = actual.hessians[axis].to_dense().unwrap();
                let expected_h = oracle.hessians[axis].to_dense().unwrap();
                close(
                    jet.first.into_iter().nth(axis).unwrap(),
                    b[(axis, 2)],
                );
                close(
                    jet.second.into_iter().nth(axis).unwrap(),
                    expected_h[(2, 2)],
                );
                for i in 0..4 {
                    close(a[(axis, i)], b[(axis, i)]);
                    for j in 0..4 {
                        close(h[(i, j)], expected_h[(i, j)]);
                    }
                }
            }
        }
    }
}

#[test]
fn actual_curve_length_preserves_author_gradient_and_hessian() {
    let out = evaluate_value_jacobian_hessians(&[3.0, 4.0], |v| {
        let zero = SecondOrderDual64::constant(0.0);
        let c = ParametricCurve::Line {
            start: XYZ::new(zero.clone(), zero.clone(), zero.clone()),
            end: XYZ::new(v[0].clone(), v[1].clone(), zero),
        };
        vec![c.length().unwrap()]
    })
    .unwrap();
    close(out.values[0], 5.0);
    let jac = out.jacobian.to_dense().unwrap();
    close(jac[(0, 0)], 0.6);
    close(jac[(0, 1)], 0.8);
    let h = out.hessians[0].to_dense().unwrap();
    close(h[(0, 0)], 16.0 / 125.0);
    close(h[(0, 1)], -12.0 / 125.0);
    close(h[(1, 1)], 9.0 / 125.0);
}
