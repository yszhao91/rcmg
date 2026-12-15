use super::fixture::Fixture;
use rcmg_cad::constraints::{
    Constraint as C, ContinuityOrder, CurveParameter, GeometricEntity, TangentAlignment,
};
use rcmg_core::XYZ;
use rcmg_curve::CurveControl;
use rcmg_curve::ParametricCurve as Curve;

/// 只构造原曲线作者输入；求值与微分由原Curve/CAD求解链执行。
pub fn curve(name: &str, s: f32) -> Result<Curve, String> {
    let p = |x, y| XYZ::new(x * s, y * s, 0.);
    let z = XYZ::new(0., 0., 1.);
    Ok(match name {
        "line" => Curve::Line {
            start: p(-1., 0.),
            end: p(1., 0.),
        },
        "circle" => Curve::Circle {
            center: p(0., 0.),
            rim: p(1., 0.),
            normal: z,
        },
        "arc" => Curve::CircularArc {
            center: p(0., 0.),
            start: p(1., 0.),
            end: p(0., 1.),
            normal: z,
            clockwise: false,
        },
        "parabola" => Curve::Parabola {
            vertex: p(0., 0.),
            axis: p(0., 1.),
            lateral: p(1., 0.),
            min_parameter: -1.,
            max_parameter: 1.,
        },
        "hyperbola" => Curve::Hyperbola {
            center: p(0., 0.),
            major: p(1., 0.),
            minor: p(0., 1.),
            branch: 1,
            min_parameter: -1.,
            max_parameter: 1.,
        },
        "rational" => Curve::RationalQuadratic {
            start: p(-1., 0.),
            control: p(0., 1.),
            end: p(1., 0.),
            weight: 0.7,
        },
        "ellipse" => Curve::Ellipse {
            center: p(0., 0.),
            major: p(2., 0.),
            minor: p(0., 1.),
        },
        "elliptic-arc" => Curve::EllipticArc {
            center: p(0., 0.),
            major: p(2., 0.),
            minor: p(0., 1.),
            start_angle: 0.,
            end_angle: 1.5,
            clockwise: false,
        },
        "bezier" => Curve::Bezier {
            control_points: vec![p(-1., 0.), p(-0.3, 1.), p(0.3, 1.), p(1., 0.)],
        },
        "bspline" => Curve::BSpline {
            degree: 2,
            control_points: vec![p(-1., 0.), p(0., 1.), p(1., 0.)],
            knots: vec![0., 0., 0., 1., 1., 1.],
            weights: vec![1.; 3],
            closed: false,
        },
        _ => {
            return super::curve_splines::build(name, s)
                .ok_or_else(|| "Unknown curve representation".into());
        }
    })
}
pub(super) fn parameter(f: &mut Fixture, value: f32) -> rcmg_cad::constraints::EntityId {
    f.entity(
        GeometricEntity::Parameter(CurveParameter {
            value,
            minimum: 0.,
            maximum: 1.,
            periodic: false,
        }),
        true,
    )
}
pub fn build(
    kind: &str,
    s: f32,
    j: f32,
    input: super::curve_options::Input<'_>,
    order: ContinuityOrder,
    alignment: TangentAlignment,
) -> Result<Option<Fixture>, String> {
    if input.solve_parameter && kind != "PointOnCurve" {
        return Err("solve_for=parameter is only supported by PointOnCurve".into());
    }
    let mut f = Fixture::new();
    let c = match kind {
        "PointOnCurve" | "PointCurveDistance" | "CurveControlPoint" => {
            let curve = if kind == "PointCurveDistance"
                && !matches!(input.shape, "arc" | "elliptic-arc" | "line")
            {
                // 历史无曲线选项的输入使用默认占位 bezier，保留原直线。
                if input.shape != "bezier" {
                    return Err("Expected line, arc or elliptic-arc".into());
                }
                curve("line", s)?
            } else {
                curve(input.shape, s)?
            };
            let (lo, hi) = curve.domain();
            let t = lo + (hi - lo) * input.fraction;
            let control = if matches!(&curve, Curve::Bezier { .. } | Curve::BSpline { .. }) {
                CurveControl::Control(0)
            } else {
                CurveControl::Start
            };
            let target = if kind == "CurveControlPoint" {
                curve
                    .control_point(control)
                    .ok_or("Selected curve has no requested control")?
            } else {
                curve.point_at(t)
            };
            let id = f.curve(curve, true);
            let param = (kind != "CurveControlPoint").then(|| {
                f.entity(
                    GeometricEntity::Parameter(CurveParameter {
                        value: if input.solve_parameter {
                            // 初始扰动为参数域跨度的比例，不混入m坐标。
                            let delta =
                                0.25 * j / s * if input.fraction < 0.5 { 1.0 } else { -1.0 };
                            lo + (hi - lo) * (input.fraction + delta).clamp(0.0, 1.0)
                        } else {
                            t
                        },
                        minimum: lo,
                        maximum: hi,
                        periodic: false,
                    }),
                    !input.solve_parameter,
                )
            });
            let p = f.point(
                target.x + if input.solve_parameter { 0.0 } else { j },
                target.y
                    + if input.solve_parameter {
                        0.0
                    } else if kind == "PointCurveDistance" {
                        s + j
                    } else {
                        j
                    },
                target.z,
                input.solve_parameter,
            );
            match kind {
                "PointOnCurve" => C::PointOnCurve {
                    point: p,
                    curve: id,
                    parameter: param.expect("point-on-curve has an explicit parameter"),
                },
                "PointCurveDistance" => C::PointCurveDistance {
                    point: p,
                    curve: id,
                    parameter: param.expect("point-curve-distance has an explicit parameter"),
                    distance: s,
                },
                _ => C::CurveControlPoint {
                    curve: id,
                    control,
                    point: p,
                },
            }
        }
        "CurveCoincident" | "CurveTangent" | "CurveContinuity" => {
            if matches!(input.shape, "arc-line" | "arc-arc") {
                if kind != "CurveTangent" {
                    return Err("Arc joins require CurveTangent".into());
                }
                return Ok(Some(super::arcs::join(
                    s,
                    j,
                    input.shape == "arc-arc",
                    alignment,
                )));
            }
            if kind == "CurveTangent" && input.shape != "bezier" {
                return Err("Expected bezier, arc-line or arc-arc".into());
            }
            let a = f.curve(
                Curve::Line {
                    start: XYZ::new(-s, 0., 0.),
                    end: XYZ::new(0., 0., 0.),
                },
                true,
            );
            let sign = if alignment == TangentAlignment::Opposite {
                -1.
            } else {
                1.
            };
            let b = f.curve(
                Curve::Bezier {
                    control_points: vec![
                        XYZ::new(j, j, 0.),
                        XYZ::new(sign * s * 0.5, j, 0.),
                        XYZ::new(sign * s, j * 0.25, 0.),
                    ],
                },
                false,
            );
            let pa = parameter(&mut f, 1.);
            let pb = parameter(&mut f, 0.);
            match kind {
                "CurveCoincident" => C::CurveCoincident {
                    curve_a: a,
                    parameter_a: pa,
                    curve_b: b,
                    parameter_b: pb,
                },
                "CurveTangent" => C::CurveTangent {
                    curve_a: a,
                    parameter_a: pa,
                    curve_b: b,
                    parameter_b: pb,
                    alignment,
                    coincident: true,
                },
                _ => C::CurveContinuity {
                    curve_a: a,
                    parameter_a: pa,
                    curve_b: b,
                    parameter_b: pb,
                    order,
                    alignment,
                },
            }
        }
        _ => return Ok(None),
    };
    f.primary(c);
    Ok(Some(f))
}
