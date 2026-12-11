//! 完整区间同一性；仅构造作者数据、调用原证书并整理显示，不写重合算法。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::{ParametricCurve, sample_curve};
use serde_json::{Value, json};

pub fn run(input: &Value) -> Result<Output, String> {
    let kind = input["kind"].as_str().ok_or("缺少kind")?;
    let origin = number(input, "origin_m", -1e16, 1e16)?;
    let scale = number(input, "scale_m", 1e-8, 1e4)?;
    let bend = number(input, "second_bend", 0.25, 2.0)?;
    let first = number(input, "first_fraction", 0.0, 1.0)?;
    let last = number(input, "last_fraction", 0.0, 1.0)?;
    let other_first = number(input, "other_first_fraction", 0.0, 1.0)?;
    let other_last = number(input, "other_last_fraction", 0.0, 1.0)?;
    let gap = number(input, "display_separation", 0.0, 1.0)?;
    let segments = count(input, "segments", 16, 128)?;
    let (a, b) = match kind {
        "same-bezier" => {
            let a = super::parametric_native::input::curve("bezier", origin, scale, 1.0)?;
            (a.clone(), a)
        }
        "reverse-line" | "rounded-alias" => {
            let (start, end) = (
                XYZ::new(origin, 0.0, 0.0),
                XYZ::new(origin + scale, 0.0, 0.0),
            );
            (
                ParametricCurve::Line { start, end },
                ParametricCurve::Line {
                    start: end,
                    end: start,
                },
            )
        }
        "different-nurbs" => {
            let a = super::parametric_native::input::curve("bspline", origin, scale, 1.0)?;
            let mut b = a.clone();
            if let ParametricCurve::BSpline { control_points, .. } = &mut b {
                control_points[1].y *= bend;
            }
            (a, b)
        }
        _ => return Err("未知同一性情形".into()),
    };
    if !a.is_valid() || !b.is_valid() {
        return Err("来源曲线非法".into());
    }
    let domain = a.domain();
    let other_domain = b.domain();
    let native = |domain: (f64, f64), fraction: f64| domain.0 + (domain.1 - domain.0) * fraction;
    let range = (native(domain, first), native(domain, last));
    let other_range = (
        native(other_domain, other_first),
        native(other_domain, other_last),
    );
    let before = (a.clone(), b.clone());
    let certificate = a.coincident_interval(&b, range, other_range, 0.0);
    let raw = |p: XYZ<f64>| [p.x, p.y, p.z];
    let points = |c: &ParametricCurve<f64>, r: (f64, f64)| {
        (0..=segments)
            .map(|i| c.point_at(r.0 + (r.1 - r.0) * i as f64 / segments as f64))
            .collect::<Vec<_>>()
    };
    let ap = points(&a, range);
    let bp = points(&b, other_range);
    let display = |p: XYZ<f64>, shift: f64| [(p.x - origin) / scale, p.y / scale + shift, 0.0];
    let paths = vec![
        line(
            sample_curve(&a, segments + 1)
                .into_iter()
                .map(|p| display(p, 0.0))
                .collect(),
            "#b5bdcc",
        ),
        line(
            ap.iter().copied().map(|p| display(p, 0.0)).collect(),
            "#285ed0",
        ),
        line(
            bp.iter().copied().map(|p| display(p, gap)).collect(),
            "#d47327",
        ),
    ];
    let summary = json!({"demo":"curve-coincidence-proof","kind":kind,"certificate":certificate,
        "decision":match certificate{Some(true)=>"certified_same",Some(false)=>"certified_different",None=>"unresolved"},
        "source_domain":[domain.0,domain.1],"other_domain":[other_domain.0,other_domain.1],
        "source_range":[range.0,range.1],"other_range":[other_range.0,other_range.1],
        "same_representation":a==b,"sampled_endpoints_alias":ap.first()==bp.first() && ap.last()==bp.last(),"source_unchanged":a==before.0 && b==before.1,
        "first_samples_m":ap.iter().copied().map(raw).collect::<Vec<_>>(),"other_samples_m":bp.iter().copied().map(raw).collect::<Vec<_>>(),
        "display_separation_only":true,"tolerance_m":0.0,
        "scope":"原表示同值或精确反向Line的符号证书；未知不是不重合。显示分开/采样重合都不能代替区间证明。"});
    let labels = vec![
        Label {
            point: display(ap[0], 0.0),
            text: "A：原native区间".into(),
        },
        Label {
            point: display(bp[0], gap),
            text: "B：仅显示分开".into(),
        },
    ];
    let mut output = Output::plot(summary, paths);
    output.scene.labels = labels;
    Ok(output)
}
