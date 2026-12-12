//! 一条原曲线与原Line参数域；不同于普通有限曲线对页面。
use super::*;
use crate::model::{Output, count, number};
use rcmg_curve::ParametricCurve;
use serde_json::{Value, json};
pub(super) fn run(input: &Value) -> Result<Output, String> {
    let scale = 10_f64.powf(number(input, "scale_exponent", -12., 12.)?) as f32;
    let tolerance = scale * number(input, "tolerance_ratio", 1e-8, 0.001)? as f32;
    let height = number(input, "line_height_ratio", -1., 2.)?;
    let x = number(input, "origin_x_ratio", -2., 2.)?;
    let segments = count(input, "segments", 32, 256)?;
    let domain = domain(&input["domain"])?;
    let p = |x: f64, y: f64| {
        XYZ::new(
            (x * f64::from(scale)) as f32,
            (y * f64::from(scale)) as f32,
            0.,
        )
    };
    let curve = match input["family"].as_str() {
        Some("bezier") => ParametricCurve::Bezier {
            control_points: vec![p(-1., 1.), p(0., -2.), p(1., 1.)],
        },
        Some("circle") => ParametricCurve::Circle {
            center: p(0., 0.),
            rim: p(1., 0.),
            normal: XYZ::new(0., 0., 1.),
        },
        _ => return Err("Invalid curve family".into()),
    };
    let line_points = [p(x, height), p(x + 1., height)];
    let linear = ParametricCurve::Line {
        start: line_points[0],
        end: line_points[1],
    };
    let before = (curve.clone(), linear.clone());
    let report = curve
        .intersections_with_line(&linear, domain, tolerance)
        .map_err(|e| e.to_string())?;
    let range = curve.domain();
    let samples = (0..=segments)
        .map(|i| {
            draw(
                curve.point_at(range.0 + (range.1 - range.0) * i as f32 / segments as f32),
                scale,
            )
        })
        .collect();
    let (path, mut labels) = source(line_points, domain, scale, "#637082");
    let mut markers = line(
        report
            .intersections
            .iter()
            .map(|p| draw(p.point, scale))
            .collect(),
        "#d56b19",
    );
    markers.points_only = true;
    labels.extend(report.intersections.iter().map(|p| Label {
        point: draw(p.point, scale),
        text: format!("curve {:.4} / line {:.4}", p.t1, p.t2.unwrap()),
    }));
    let summary = json!({"demo":"curve-linear-query","display_scale_m":scale,"tolerance_m":tolerance,
        "line_points_m":line_points.map(raw),"domain":input["domain"],"curve_family":input["family"],
        "intersections":report.intersections.iter().map(|p|json!({"point_m":raw(p.point),"t1":p.t1,"t2":p.t2,"kind":format!("{:?}",p.intersection_type)})).collect::<Vec<_>>(),
        "complete_within_tolerance":report.is_complete_within_tolerance(),"unresolved":report.unresolved.iter().map(|r|json!({"ranges":r.ranges.map(|(a,b)|[a,b]),"reason":format!("{:?}",r.reason)})).collect::<Vec<_>>(),
        "visited_regions":report.visited_regions,"source_unchanged":before==(curve,linear),
        "scope":"原f32曲线XY投影与原两点定义的线域；非线性全域仍未获证。空候选不是无交；画布截取不改变原无限线。"});
    Ok(Output::plot(summary, vec![line(samples, "#2963c3"), path, markers]).with_labels(labels))
}
