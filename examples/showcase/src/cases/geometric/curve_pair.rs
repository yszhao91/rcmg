//! 已知曲率的接头。每个轮廓在原点沿 X 轴，曲率向量为 +Y/s（直线为零）。
//! 只造输入与读取原几何，移动的接点由 CAD 求解，不在显示端对齐。
use super::fixture::Fixture;
use crate::model::{Label, Scene, line, xyz};
use rcmg_cad::constraints::{
    Constraint as C, ContinuityOrder, CurveParameter, GeometricEntity as E, TangentAlignment,
};
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve as Curve;
use serde_json::{Value, json};

fn profile(name: &str, s: f32, sign: f32, left: bool) -> Result<(Curve, f32), String> {
    let p = |x, y| XYZ::new(x * sign * s, y * s, 0.);
    let zero = XYZ::ZERO;
    let normal = XYZ::new(0., 0., sign);
    let center = p(0., 1.);
    let t = if left { 1. } else { 0. };
    let k = if left { -1. } else { 1. };
    let ends = |far| if left { (far, zero) } else { (zero, far) };
    let (start, end) = ends(p(k, 0.5));
    let control = p(k, 0.);
    // 半轴 4s、2s 使长轴端点的曲率半径 (2s)²/(4s) = s。
    let ellipse_center = p(0., 4.);
    let major = p(0., -4.);
    let minor = p(2., 0.);
    let (c, at) = match name {
        "line" => {
            let (start, end) = ends(p(k, 0.));
            (Curve::Line { start, end }, t)
        }
        "circle" => (
            Curve::Circle {
                center,
                rim: zero,
                normal,
            },
            0.,
        ),
        "arc" => {
            let (start, end) = ends(p(k, 1.));
            (
                Curve::CircularArc {
                    center,
                    start,
                    end,
                    normal,
                    clockwise: false,
                },
                t,
            )
        }
        "ellipse" => (
            Curve::Ellipse {
                center: ellipse_center,
                major,
                minor,
            },
            0.,
        ),
        "elliptic-arc" => (
            Curve::EllipticArc {
                center: ellipse_center,
                major,
                minor,
                start_angle: -t,
                end_angle: 1. - t,
                clockwise: false,
            },
            t,
        ),
        "parabola" => (
            Curve::Parabola {
                vertex: zero,
                axis: p(0., 0.5),
                lateral: p(1., 0.),
                min_parameter: -1.,
                max_parameter: 1.,
            },
            0.,
        ),
        "hyperbola" => (
            Curve::Hyperbola {
                center: p(0., -1.),
                major: p(0., 1.),
                minor: p(1., 0.),
                branch: 1,
                min_parameter: -1.,
                max_parameter: 1.,
            },
            0.,
        ),
        "bezier" => (
            Curve::Bezier {
                control_points: vec![start, p(k * 0.5, 0.), end],
            },
            t,
        ),
        "rational" => (
            Curve::RationalQuadratic {
                start,
                control,
                end,
                weight: 0.5,
            },
            t,
        ),
        "bspline" => (
            Curve::BSpline {
                degree: 2,
                control_points: vec![start, control, end],
                weights: vec![1., 0.5, 1.],
                knots: vec![2., 2., 2., 5., 5., 5.],
                closed: false,
            },
            2. + 3. * t,
        ),
        _ => return Err("未知接头曲线类型 / Unknown join curve".into()),
    };
    Ok((c, at))
}

pub(super) fn build(
    input: &Value,
    s: f32,
    j: f32,
    order: ContinuityOrder,
    alignment: TangentAlignment,
) -> Result<Fixture, String> {
    let name = |key: &str| {
        input[key]
            .as_str()
            .ok_or("接头需要两条曲线 / Both curves are required")
    };
    let (a, ta) = profile(name("curve_a")?, s, 1., true)?;
    let (b, tb) = profile(
        name("curve_b")?,
        s,
        if alignment == TangentAlignment::Opposite {
            -1.
        } else {
            1.
        },
        false,
    )?;
    let mut f = Fixture::new();
    let pa = CurveParameter::for_curve(&a, ta).ok_or("Invalid A")?;
    let mut pb = CurveParameter::for_curve(&b, tb).ok_or("Invalid B")?;
    pb.value += j / s * (pb.maximum - tb).min(1.);
    let curve_a = f.curve(a, true);
    let curve_b = f.curve(b, true);
    let parameter_a = f.entity(E::Parameter(pa), true);
    let parameter_b = f.entity(E::Parameter(pb), false);
    f.primary(C::CurveContinuity {
        curve_a,
        curve_b,
        parameter_a,
        parameter_b,
        order,
        alignment,
    });
    Ok(f)
}

/// 显示当前接点和切向，另报与求解器归一化残差独立的物理量。
pub(super) fn inspect(scene: &mut Scene, entities: &[E], scale: f32) -> Result<Value, String> {
    let [E::Curve(a), E::Curve(b), E::Parameter(pa), E::Parameter(pb)] = entities else {
        return Err("Invalid join state".into());
    };
    let (a, b) = (a.jet(pa.resolved()), b.jet(pb.resolved()));
    let (ta, ka) = a.differential_frame().ok_or("Singular A")?;
    let (tb, kb) = b.differential_frame().ok_or("Singular B")?;
    for (at, t, label, color) in [(a.point, ta, "A", "#2962b3"), (b.point, tb, "B", "#c05120")] {
        let end = at + t * scale * if label == "A" { -0.42 } else { 0.32 };
        scene.lines.push(line(vec![xyz(at), xyz(end)], color));
        scene.labels.push(Label {
            point: xyz(end),
            text: label.into(),
        });
    }
    Ok(
        json!({"parameter_a":pa.resolved(),"parameter_b":pb.resolved(),"gap_m":(a.point-b.point).length(),"tangent_dot":ta.dot(tb),"curvature_gap_per_m":(ka-kb).length(),"curvature_a_per_m":xyz(ka),"curvature_b_per_m":xyz(kb)}),
    )
}
