//! 同一ParametricCurve在f64与显式窄化f32上的真实消费者；仅构造和显示。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::{Curve, sample_curve};
use serde_json::{Value, json};

pub(super) mod input;

pub fn run(value: &Value) -> Result<Output, String> {
    let origin = number(value, "origin_m", -1e9, 1e9)?;
    let scale = number(value, "scale_m", 1e-8, 1e4)?;
    let fraction = number(value, "fraction", 0.0, 1.0)?;
    let weight = number(value, "weight", 0.01, 10.0)?;
    let segments = count(value, "segments", 8, 128)?;
    let family = value["family"].as_str().ok_or("缺少family")?;
    let curve = input::curve(family, origin, scale, weight)?;
    if !curve.is_valid() {
        return Err("演示输入不构成合法f64曲线".into());
    }
    let narrowed = curve.map_scalar(|x| *x as f32);
    let (start, end) = curve.domain();
    let parameter = start + (end - start) * fraction;
    let jet = curve.jet(parameter);
    let point = curve.point_at(parameter);
    let length = curve
        .length()
        .map_err(|error| format!("曲线弧长估计失败: {error}"))?;
    let coordinates = |p: XYZ<f64>| [p.x, p.y, p.z];
    // 渲染回执使用局部坐标/名义尺度。原值、导数及f32窄化损失仍完整保留。
    let display = |p: XYZ<f64>| [(p.x - origin) / scale, p.y / scale, p.z / scale];
    let mut paths = vec![line(
        sample_curve(&curve, segments + 1)
            .into_iter()
            .map(display)
            .collect(),
        "#148563",
    )];
    let f32_valid = narrowed.is_valid();
    let comparison = if f32_valid {
        let f32_parameter = parameter as f32;
        let f32_point = narrowed.point_at(f32_parameter);
        let widened = XYZ::new(
            f64::from(f32_point.x),
            f64::from(f32_point.y),
            f64::from(f32_point.z),
        );
        paths.push(line(
            sample_curve(&narrowed, segments + 1)
                .into_iter()
                .map(|p| display(XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z))))
                .collect(),
            "#d65f38",
        ));
        json!({"valid":true,"point_m":coordinates(widened),
            "point_difference_m":coordinates(widened-point),"parameter":f32_parameter})
    } else {
        json!({"valid":false,"reason":"显式窄化使控制数据退化；未调用非法f32曲线"})
    };
    let first_length =
        rcmg_core::reduction::norm([jet.first.x, jet.first.y, jet.first.z].into_iter());
    let mut labels = vec![Label {
        point: display(point),
        text: "f64 采样点 / point".into(),
    }];
    if first_length > 0.0 {
        let tangent_end = point + Curve::tangent(&curve, parameter) * (scale * 0.3);
        paths.push(line(vec![display(point), display(tangent_end)], "#245eae"));
        labels.push(Label {
            point: display(tangent_end),
            text: "单位切向 / tangent".into(),
        });
    }
    Ok(Output::plot(json!({
        "family":family,"precision":"native f64","origin_m":origin,"scale_m":scale,
        "native_domain":[start,end],"parameter":parameter,"fraction":fraction,
        "point_m":coordinates(point),"jet_point_m":coordinates(jet.point),
        "first_m_per_parameter":coordinates(jet.first),"second_m_per_parameter2":coordinates(jet.second),
        "length_estimate_m":length,"f32_comparison":comparison,
        "display":"XY正视图，局部坐标除以scale_m；绿=f64，橙=显式窄化f32，蓝=单位切向。窄化差异不等于f64已证明正确。",
        "scope":"10种原生曲线求值/导数/统一Curve；弧长为64段估计；f64编辑/偏移与AD另验。"
    }), paths).with_labels(labels))
}
