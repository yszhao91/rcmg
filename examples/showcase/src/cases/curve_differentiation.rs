//! 单独演示曲线实际参数的一/二阶微分；只调用同一Curve和Calculus，不复制导数。
use crate::model::{Label, Output, count, line, number};
use rcmg_calculus::{SecondOrderDual64, evaluate_value_jacobian_hessians};
use rcmg_core::XYZ;
use rcmg_curve::{Curve, sample_curve};
use serde_json::{Value, json};

pub fn run(input: &Value) -> Result<Output, String> {
    let origin = number(input, "origin_m", -1e9, 1e9)?;
    let scale = number(input, "scale_m", 1e-8, 1e4)?;
    let fraction = number(input, "fraction", 0.0, 1.0)?;
    let weight = number(input, "weight", 0.01, 10.0)?;
    let arrows = number(input, "arrow_scale", 0.01, 1.0)?;
    let segments = count(input, "segments", 8, 128)?;
    let family = input["family"].as_str().ok_or("缺少family")?;
    let curve = super::parametric_native::input::curve(family, origin, scale, weight)?;
    if !curve.is_valid() {
        return Err("演示输入不构成合法f64曲线".into());
    }
    let (a, b) = curve.domain();
    let t = a + (b - a) * fraction;
    let differentiable = curve.map_scalar(|x| SecondOrderDual64::constant(*x));
    let out = evaluate_value_jacobian_hessians(&[t], |v| {
        let point = Curve::evaluate(&differentiable, v[0].clone());
        vec![point.x, point.y, point.z]
    })
    .map_err(|e| format!("曲线自动微分失败: {e:?}"))?;
    let jac = out
        .jacobian
        .to_dense()
        .map_err(|e| format!("Jacobian读取失败: {e:?}"))?;
    let first = [jac[(0, 0)], jac[(1, 0)], jac[(2, 0)]];
    let mut second = [0.0; 3];
    for (axis, target) in second.iter_mut().enumerate() {
        *target = out.hessians[axis]
            .to_dense()
            .map_err(|e| format!("Hessian读取失败: {e:?}"))?[(0, 0)];
    }
    let jet = curve.jet(t);
    let array = |p: XYZ<f64>| [p.x, p.y, p.z];
    let native_first = array(jet.first);
    let native_second = array(jet.second);
    let display = |p: XYZ<f64>| [(p.x - origin) / scale, p.y / scale, p.z / scale];
    let point = curve.point_at(t);
    // 箭头只在无量纲显示坐标中绘制，不能把不同参数量纲的导数当世界m位移。
    // 先局部化还能避免大原点吞掉可见的导数箭头。
    let anchor = display(point);
    let first_end = core::array::from_fn(|i| anchor[i] + first[i] / scale * arrows);
    let second_end = core::array::from_fn(|i| anchor[i] + second[i] / scale * arrows);
    let error = first
        .iter()
        .chain(second.iter())
        .zip(native_first.iter().chain(native_second.iter()))
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    let summary = json!({"demo":"curve-differentiation","family":family,"parameter":t,"native_domain":[a,b],
        "point_m":out.values.as_slice(),"first_m_per_parameter":first,"second_m_per_parameter2":second,
        "native_first":native_first,"native_second":native_second,"max_derivative_difference":error,
        "arrow_scale":arrows,"source_unchanged":true,"precision":"f64; actual sparse forward AD and Hessian",
        "scope":"parameter derivatives at the current branch; no finite differences; no interval certificate or derivative at a discontinuity",
        "display":"dimensionless local coordinates divided by scale_m; derivative arrows are glyphs per one native parameter / parameter squared, scaled by arrow_scale; they are not scene-space displacements or curvature vectors"});
    Ok(Output::plot(
        summary,
        vec![
            line(
                sample_curve(&curve, segments + 1)
                    .into_iter()
                    .map(display)
                    .collect(),
                "#67778d",
            ),
            line(vec![anchor, first_end], "#d76524"),
            line(vec![anchor, second_end], "#8258b8"),
        ],
    )
    .with_labels(vec![
        Label {
            point: display(point),
            text: format!("t={t:.4}"),
        },
        Label {
            point: first_end,
            text: "一阶导 / first × arrow_scale".into(),
        },
        Label {
            point: second_end,
            text: "二阶导 / second × arrow_scale".into(),
        },
    ]))
}
