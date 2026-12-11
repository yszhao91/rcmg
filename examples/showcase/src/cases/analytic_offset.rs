//! 两个独立页面共享纯适配：直线保型与圆/弧保型，算法只调用原Curve Owner。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::{FloatScalar, XYZ};
use rcmg_curve::ParametricCurve;
use serde_json::{Value, json};

pub fn run(input: &Value, circular: bool) -> Result<Output, String> {
    match input["precision"].as_str() {
        Some("f32") => evaluate::<f32>(input, circular),
        Some("f64") => evaluate::<f64>(input, circular),
        _ => Err("precision必须f32/f64".into()),
    }
}
fn evaluate<T: FloatScalar>(i: &Value, circular: bool) -> Result<Output, String> {
    let exponent = number(i, "scale_exponent", -300., 300.)?;
    let scale = T::from_f64(10.0_f64.powf(exponent));
    if !scale.value().is_finite() || scale <= T::ZERO {
        return Err("当前精度不能表示正有限scale_m".into());
    }
    let distance = scale * T::from_f64(number(i, "distance_ratio", -1.5, 1.5)?);
    let segments = count(i, "segments", 16, 256)?;
    let point = XYZ::new(
        scale * T::from_f64(number(i, "pick_x_ratio", -3., 3.)?),
        scale * T::from_f64(number(i, "pick_y_ratio", -3., 3.)?),
        T::ZERO,
    );
    let reverse = i["reverse"].as_bool().ok_or("缺少reverse")?;
    let normal = if reverse { -XYZ::Z } else { XYZ::Z };
    let (curve, kind) = if circular {
        let clockwise = i["clockwise"].as_bool().ok_or("缺少clockwise")?;
        let family = i["family"].as_str().ok_or("缺少family")?;
        match family {
            "circle" => (
                ParametricCurve::Circle {
                    center: XYZ::ZERO,
                    rim: XYZ::new(scale, T::ZERO, T::ZERO),
                    normal,
                },
                "circle",
            ),
            "arc" => {
                let angle = number(i, "end_angle_degrees", 30., 300.)?.to_radians();
                (
                    ParametricCurve::CircularArc {
                        center: XYZ::ZERO,
                        start: XYZ::new(scale, T::ZERO, T::ZERO),
                        end: XYZ::new(
                            scale * T::from_f64(angle.cos()),
                            scale * T::from_f64(angle.sin()),
                            T::ZERO,
                        ),
                        normal,
                        clockwise,
                    },
                    "arc",
                )
            }
            _ => return Err("family必须circle/arc".into()),
        }
    } else {
        let angle = number(i, "angle_degrees", -180., 180.)?.to_radians();
        let v = XYZ::new(
            scale * T::from_f64(angle.cos()),
            scale * T::from_f64(angle.sin()),
            T::ZERO,
        );
        let (start, end) = if reverse { (v, -v) } else { (-v, v) };
        (ParametricCurve::Line { start, end }, "line")
    };
    let before = curve.clone();
    let result = curve.offset_analytic_2d(distance);
    let picked = curve.offset_distance_2d(point).map_err(|e| e.to_string())?;
    let raw = |p: XYZ<T>| [p.x.value(), p.y.value(), p.z.value()];
    let draw = |p: XYZ<T>| {
        [
            p.x.value() / scale.value(),
            p.y.value() / scale.value(),
            p.z.value() / scale.value(),
        ]
    };
    let domain = curve.domain();
    let sample = |c: &ParametricCurve<T>| {
        (0..=segments)
            .map(|n| {
                let t = domain.0 + (domain.1 - domain.0) * T::from_f64(n as f64 / segments as f64);
                c.point_at(t)
            })
            .collect::<Vec<_>>()
    };
    let source = sample(&curve);
    let mut labels = vec![Label {
        point: draw(point),
        text: "侧向拾取 / Probe".into(),
    }];
    if !circular {
        let mut first = draw(source[0]);
        first[1] -= 0.2;
        let mut last = draw(source[segments]);
        last[1] += 0.2;
        labels.push(Label {
            point: first,
            text: "原生起点 / Start".into(),
        });
        labels.push(Label {
            point: last,
            text: "原生终点 / End".into(),
        });
    }
    let mut paths = vec![line(source.iter().copied().map(draw).collect(), "#a0aab8")];
    let (status, error, offset_points) = match &result {
        Ok(offset) => {
            let points = sample(offset);
            paths.push(line(points.iter().copied().map(draw).collect(), "#d47327"));
            for index in [0, segments / 2, segments] {
                paths.push(line(
                    vec![draw(source[index]), draw(points[index])],
                    "#bdc6d5",
                ));
            }
            (
                "offset",
                None,
                Some(points.into_iter().map(raw).collect::<Vec<_>>()),
            )
        }
        Err(error) => ("rejected", Some(format!("{error:?}")), None),
    };
    let mut marker = line(vec![draw(point)], "#285ed0");
    marker.points_only = true;
    paths.push(marker);
    let summary = json!({"demo":if circular{"analytic-circular-offset"}else{"analytic-line-offset"},"precision":i["precision"],"source_kind":kind,"result_kind":result.as_ref().ok().map(curve_kind),"result_native_domain":result.as_ref().ok().map(|c|{let(a,b)=c.domain();[a.value(),b.value()]}),"result_metadata":result.as_ref().ok().map(metadata),"source_metadata":metadata(&curve),"status":status,"error":error,"scale_m":scale.value(),"distance_m":distance.value(),"picked_signed_distance_m":picked.value(),"pick_point_m":raw(point),"source_points_m":source.into_iter().map(raw).collect::<Vec<_>>(),"offset_points_m":offset_points,"native_domain":[domain.0.value(),domain.1.value()],"source_unchanged":before==curve,"display_scale_m":scale.value(),"scope":"灰=原解析曲线，橙=原Owner保型结果，蓝=点击点。计算/回执用m；画布每单位为scale_m米，只做显式显示缩放。正偏移Z×T向左，圆顺逆方向决定内外；半径消失明确拒绝。圆/弧拾取用支持圆，线用支持直线；不是最近点/材料域证书。"});
    let mut out = Output::plot(summary, paths);
    out.scene.labels = labels;
    Ok(out)
}
fn curve_kind<T>(c: &ParametricCurve<T>) -> &'static str {
    match c {
        ParametricCurve::Line { .. } => "line",
        ParametricCurve::Circle { .. } => "circle",
        ParametricCurve::CircularArc { .. } => "arc",
        _ => "other",
    }
}
fn metadata<T: FloatScalar>(c: &ParametricCurve<T>) -> Value {
    match c {
        ParametricCurve::Circle { normal, .. } => {
            json!({"normal":[normal.x.value(),normal.y.value(),normal.z.value()]})
        }
        ParametricCurve::CircularArc {
            normal, clockwise, ..
        } => {
            json!({"normal":[normal.x.value(),normal.y.value(),normal.z.value()],"clockwise":clockwise})
        }
        _ => json!({}),
    }
}
