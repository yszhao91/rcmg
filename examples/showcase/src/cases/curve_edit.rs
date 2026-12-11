//! 编辑示例只生成作者数据、调用原Curve并绘图，不复制切分/节点插入算法。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use serde_json::{Value, json};

pub fn run(id: &str, input: &Value) -> Result<Output, String> {
    let origin = number(input, "origin_m", -1e9, 1e9)?;
    let scale = number(input, "scale_m", 1e-8, 1e4)?;
    let first = number(input, "first_fraction", 0.01, 0.99)?;
    let second = number(input, "second_fraction", 0.01, 0.99)?;
    let weight = number(input, "weight", 0.01, 10.0)?;
    let gap = number(input, "display_separation", 0.0, 2.0)?;
    let segments = count(input, "segments", 8, 128)?;
    let family = input["family"].as_str().ok_or("缺少family")?;
    let source = super::parametric_native::input::curve(family, origin, scale, weight)?;
    if !source.is_valid() {
        return Err("原曲线非法".into());
    }
    let before = source.clone();
    let (start, end) = source.domain();
    let a = start + (end - start) * first;
    let b = start + (end - start) * second;
    let closed = matches!(
        source,
        ParametricCurve::Circle { .. } | ParametricCurve::Ellipse { .. }
    );
    let pieces = if id == "curve-split" {
        if closed {
            let (x, y) = source.split_closed_at(a, b).map_err(|e| e.to_string())?;
            let span = (b - a).rem_euclid(end - start);
            vec![(x, a, a + span), (y, a + span, a + end - start)]
        } else {
            let (x, y) = source.split_at(a).map_err(|e| e.to_string())?;
            vec![(x, start, a), (y, a, end)]
        }
    } else {
        let (l, h) = (a.min(b), a.max(b));
        vec![(
            source.segment_between(l, h).map_err(|e| e.to_string())?,
            l,
            h,
        )]
    };
    let display =
        |p: XYZ<f64>, offset: f64| [(p.x - origin) / scale + offset, p.y / scale, p.z / scale];
    let coords = |p: XYZ<f64>| [p.x, p.y, p.z];
    let sample = |curve: &ParametricCurve<f64>| {
        let (l, h) = curve.domain();
        (0..=segments)
            .map(|i| curve.point_at(l + (h - l) * i as f64 / segments as f64))
            .collect::<Vec<_>>()
    };
    let mut paths = vec![line(
        sample(&source)
            .into_iter()
            .map(|p| display(p, 0.0))
            .collect(),
        "#a7adb8",
    )];
    let mut receipts = vec![];
    let mut labels = vec![];
    let mut max_error = 0.0_f64;
    for (index, (part, l, h)) in pieces.iter().enumerate() {
        let (c, d) = part.domain();
        let offset = if id == "curve-split" {
            if index == 0 { -gap } else { gap }
        } else {
            0.0
        };
        let mut samples = vec![];
        for i in 0..=segments {
            let f = i as f64 / segments as f64;
            let t = c + (d - c) * f;
            let original_t = l + (h - l) * f;
            let actual = part.point_at(t);
            let expected = source.point_at(original_t);
            let delta = actual - expected;
            let error = rcmg_core::reduction::norm([delta.x, delta.y, delta.z].into_iter());
            max_error = max_error.max(error);
            samples.push(json!({"parameter":t,"source_parameter":original_t,"point_m":coords(actual),"source_point_m":coords(expected),"error_m":error}));
        }
        paths.push(line(
            sample(part)
                .into_iter()
                .map(|p| display(p, offset))
                .collect(),
            if index == 0 { "#245eae" } else { "#d47327" },
        ));
        labels.push(Label {
            point: display(part.point_at(c + (d - c) * 0.5), offset),
            text: if id == "curve-split" {
                format!("段 {} / Part {}", index + 1, index + 1)
            } else {
                "保留区间 / Kept interval".into()
            },
        });
        receipts.push(json!({"native_domain":[c,d],"source_range":[l,h],"display_offset_dimensionless":offset,"samples":samples}));
    }
    Ok(Output::plot(json!({"demo":id,"precision":"native f64","family":family,"source_domain":[start,end],"source_unchanged":source==before,
  "first_parameter":a,"second_parameter":b,"parts":receipts,"max_sample_error_m":max_error,
  "scope":"同一Curve精确表示的切分/截取；误差是显示采样实测，不是连续证明。CAD作者仍按宿主精度。",
  "display":"灰为原曲线，蓝/橙为新曲线；切分时只在绘图坐标左右分开display_separation，原m坐标未移动。"
 }),paths).with_labels(labels))
}
