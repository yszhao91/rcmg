//! XY完整区间退化三态；样点仅显示，不用样点替代Curve原证书。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::{ParametricCurve, sample_curve};
use serde_json::{Value, json};

pub fn run(input: &Value) -> Result<Output, String> {
    let kind = input["kind"].as_str().ok_or("缺少kind")?;
    let scale = 10.0_f64.powf(number(input, "scale_exponent", -200.0, 200.0)?);
    let ratio = number(input, "tolerance_ratio", 1e-16, 4.0)?;
    let first = number(input, "first_fraction", 0.0, 1.0)?;
    let last = number(input, "last_fraction", 0.0, 1.0)?;
    let segments = count(input, "segments", 16, 128)?;
    let source = match kind {
        "line" => ParametricCurve::Line {
            start: XYZ::ZERO,
            end: XYZ::new(scale, 0.0, scale),
        },
        "closed-bezier" => ParametricCurve::Bezier {
            control_points: vec![
                XYZ::ZERO,
                XYZ::new(scale, scale, 0.0),
                XYZ::new(-scale, scale, 0.0),
                XYZ::ZERO,
            ],
        },
        "vertical-nurbs" => ParametricCurve::BSpline {
            degree: 2,
            control_points: vec![
                XYZ::ZERO,
                XYZ::new(0.0, 0.0, 0.5 * scale),
                XYZ::new(0.0, 0.0, scale),
            ],
            knots: vec![2.0, 2.0, 2.0, 5.0, 5.0, 5.0],
            weights: vec![1.0; 3],
            closed: false,
        },
        "held-arc" => ParametricCurve::CircularArc {
            center: XYZ::ZERO,
            start: XYZ::new(scale, 0.0, 0.0),
            end: XYZ::new(0.0, scale, 0.0),
            normal: XYZ::Z,
            clockwise: false,
        },
        _ => return Err("未知退化证书情形".into()),
    };
    if !source.is_valid() {
        return Err("来源曲线非法".into());
    }
    let domain = source.domain();
    let range = (
        domain.0 + (domain.1 - domain.0) * first,
        domain.0 + (domain.1 - domain.0) * last,
    );
    let tolerance = scale * ratio;
    let before = source.clone();
    let certificate = source.planar_interval_is_degenerate(range, tolerance);
    let raw = |p: XYZ<f64>| [p.x, p.y, p.z];
    let selected: Vec<_> = (0..=segments)
        .map(|i| source.point_at(range.0 + (range.1 - range.0) * i as f64 / segments as f64))
        .collect();
    let display = |p: XYZ<f64>| [p.x / scale, p.y / scale, 0.0];
    let mut marker = line(vec![display(selected[0])], "#d47327");
    marker.points_only = true;
    let paths = vec![
        line(
            sample_curve(&source, segments + 1)
                .into_iter()
                .map(display)
                .collect(),
            "#b5bdcc",
        ),
        line(selected.iter().copied().map(display).collect(), "#d47327"),
        marker,
        line(vec![[0.0, -0.3, 0.0], [ratio, -0.3, 0.0]], "#285ed0"),
    ];
    let summary = json!({"demo":"curve-planar-degeneracy","kind":kind,"certificate":certificate,
        "decision":match certificate{Some(true)=>"certified_degenerate",Some(false)=>"certified_nondegenerate",None=>"unresolved"},
        "nominal_scale_m":scale,"source_domain":[domain.0,domain.1],"source_range":[range.0,range.1],"tolerance_m":tolerance,
        "selected_samples_m":selected.iter().copied().map(raw).collect::<Vec<_>>(),
        "XY_projection_only":true,"source_unchanged":source==before,
        "scope":"只认证完整XY投影，不认证三维长度。Line可证真假；Bezier/NURBS界太宽保未知。原弧显式端点平台沿原策略，不靠样点猜常量。"});
    let mut output = Output::plot(summary, paths);
    output.scene.labels = vec![Label {
        point: [ratio, -0.3, 0.0],
        text: "容差长度 / Tolerance".into(),
    }];
    Ok(output)
}
