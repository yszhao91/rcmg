//! 长度约束的可编辑作者输入；端点距离只作独立观察，不再仅展示converged。
use super::fixture::Fixture;
use crate::model::number;
use rcmg_cad::constraints::{Constraint, GeometricEntity};
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use serde_json::{Value, json};

pub(super) fn build(v: &Value, scale: f32, perturbation: f32) -> Result<Fixture, String> {
    let target = if v.get("target_length_m").is_some() {
        number(v, "target_length_m", 0.01, 16.)? as f32
    } else {
        2. * scale
    };
    let initial = if v.get("initial_length_m").is_some() {
        number(v, "initial_length_m", 0.01, 16.)? as f32
    } else {
        target + perturbation
    };
    let fixed = v
        .get("fixed_source")
        .map(|x| x.as_bool().ok_or("fixed_source必须为布尔值"))
        .transpose()?
        .unwrap_or(false);
    let mut fixture = Fixture::new();
    let id = fixture.curve(
        ParametricCurve::Line {
            start: XYZ::new(0., 0., 0.),
            end: XYZ::new(initial, 0., 0.),
        },
        fixed,
    );
    fixture.primary(Constraint::CurveLength {
        curve: id,
        length: target,
    });
    Ok(fixture)
}

pub(super) fn append(
    summary: &mut Value,
    before: &[GeometricEntity],
    after: &[GeometricEntity],
    constraints: &[Constraint],
) {
    if let Some(Constraint::CurveLength { curve, length }) = constraints.first() {
        let measure = |entities: &[GeometricEntity]| match &entities[curve.0] {
            GeometricEntity::Curve(ParametricCurve::Line { start, end }) => {
                let a = [start.x, start.y, start.z];
                let b = [end.x, end.y, end.z];
                Some(rcmg_core::reduction::norm(
                    (0..3).map(|i| f64::from(b[i]) - f64::from(a[i])),
                ))
            }
            _ => None,
        };
        summary["target_length_m"] = json!(length);
        summary["before_endpoint_distance_m"] = json!(measure(before));
        summary["actual_endpoint_distance_m"] = json!(measure(after));
        summary["endpoint_distance_error_m"] =
            json!(measure(after).map(|value| value - f64::from(*length)));
    }
}
