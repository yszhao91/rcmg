//! 权重反求、空间法向和曲线切向。作者仅提供几何条件，未知量由原求解器确定。
use super::{fixture::Fixture, runner::solve_fixture};
use crate::model::{Output, number};
use rcmg_cad::constraints::{
    Constraint as C, CurveParameter, EntityId, GeometricEntity as E, TangentAlignment,
};
use rcmg_core::XYZ;
use rcmg_curve::{CurveControl as K, ParametricCurve as Curve};
use serde_json::{Value, json};

fn bind(f: &mut Fixture, curve: EntityId, control: K, point: EntityId) {
    f.constraints.push(C::CurveControlPoint {
        curve,
        control,
        point,
    });
}
fn anchor(f: &mut Fixture, curve: EntityId, control: K, p: XYZ<f32>) {
    let id = f.entity(E::Point(p), true);
    bind(f, curve, control, id);
}

pub fn weight(v: &Value) -> Result<Output, String> {
    let rise = number(v, "rise_m", 0.25, 1.6)? as f32;
    let spline = v["spline"].as_bool().ok_or("spline must be boolean")?;
    let mut f = Fixture::new();
    let poles = [
        XYZ::new(-1., 0., 0.),
        XYZ::new(0., 2., 0.),
        XYZ::new(1., 0., 0.),
    ];
    let c = if spline {
        Curve::BSpline {
            control_points: poles.to_vec(),
            degree: 2,
            knots: vec![0., 0., 0., 1., 1., 1.],
            weights: vec![1., 1., 1.],
            closed: false,
        }
    } else {
        Curve::RationalQuadratic {
            start: poles[0],
            control: poles[1],
            end: poles[2],
            weight: 1.,
        }
    };
    let t = CurveParameter::for_curve(&c, 0.5).ok_or("invalid reference curve")?;
    let curve = f.curve(c, false);
    let parameter = f.entity(
        E::Parameter(CurveParameter {
            value: 1.,
            minimum: 0.01,
            maximum: 10.,
            periodic: false,
        }),
        false,
    );
    f.primary(C::CurveWeight {
        curve,
        index: 1,
        parameter,
    });
    for (i, p) in poles.into_iter().enumerate() {
        let k = if spline {
            K::Control(i)
        } else {
            [K::Start, K::Control(1), K::End][i]
        };
        anchor(&mut f, curve, k, p);
    }
    let point = f.point(0., rise, 0., true);
    let parameter = f.entity(E::Parameter(t), true);
    f.constraints.push(C::PointOnCurve {
        curve,
        point,
        parameter,
    });
    solve_fixture("CurveWeight", f, v)
}

pub fn normal(v: &Value) -> Result<Output, String> {
    let tilt = number(v, "tilt_rad", -1.45, 1.45)? as f32;
    let mut f = Fixture::new();
    let entity = f.curve(
        Curve::Circle {
            center: XYZ::ZERO,
            rim: XYZ::X,
            normal: XYZ::Z,
        },
        false,
    );
    let axis = f.entity(
        E::Line {
            start: XYZ::ZERO,
            end: XYZ::new(0., -tilt.sin(), tilt.cos()) * 1.35,
        },
        true,
    );
    f.primary(C::NormalAxis { entity, axis });
    anchor(&mut f, entity, K::Center, XYZ::ZERO);
    anchor(&mut f, entity, K::Rim, XYZ::X);
    solve_fixture("NormalAxis", f, v)
}

pub fn direction(v: &Value) -> Result<Output, String> {
    let t = number(v, "angle_rad", 0.25, 1.35)? as f32;
    let mut f = Fixture::new();
    let start = XYZ::new(-1., 0., 0.);
    let end = XYZ::X;
    let seed = start + XYZ::new(0.8, 0.6, 0.);
    let c = Curve::Bezier {
        control_points: vec![start, seed, end],
    };
    let at = CurveParameter::for_curve(&c, 0.).ok_or("invalid Bezier curve")?;
    let curve = f.curve(c, false);
    let parameter = f.entity(E::Parameter(at), true);
    let axis = f.entity(
        E::Line {
            start,
            end: start + XYZ::new(t.cos(), t.sin(), 0.) * 1.25,
        },
        true,
    );
    f.primary(C::CurveDirection {
        curve,
        parameter,
        axis,
        alignment: TangentAlignment::Same,
    });
    let origin = f.entity(E::Point(start), true);
    let handle = f.entity(E::Point(seed), false);
    bind(&mut f, curve, K::Control(0), origin);
    bind(&mut f, curve, K::Control(1), handle);
    anchor(&mut f, curve, K::Control(2), end);
    f.constraints.push(C::Distance {
        entity_a: origin,
        entity_b: handle,
        distance: 1.,
    });
    solve_fixture("CurveDirection", f, v)
}

/// 保留基础参数的序列化顺序，单独回报本次可动的系数。
pub(super) fn append(summary: &mut Value, entities: &[E], constraints: &[C]) {
    match constraints.first() {
        Some(C::CurveWeight { curve, index, .. }) => {
            summary["solved_weight"] = json!(entities[curve.0].curve_weight(*index))
        }
        Some(C::NormalAxis { entity, .. }) => {
            summary["unit_normal"] = json!(entities[entity.0].curve_normal())
        }
        Some(C::CurveDirection { curve, .. }) => {
            if let E::Curve(c) = &entities[curve.0] {
                summary["start_derivative_m"] = json!(c.jet(0.).first);
            }
        }
        _ => {}
    }
}
