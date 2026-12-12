//! 独立自交演示：装配原Bezier与原查询，不在展示层实现几何计算。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use serde_json::{Value, json};

pub fn run(input: &Value) -> Result<Output, String> {
    let scale = 10_f64.powf(number(input, "scale_exponent", -12., 12.)?) as f32;
    let tolerance = scale * number(input, "tolerance_ratio", 1e-8, 0.001)? as f32;
    let end_x = number(input, "end_x_ratio", 0., 22.)? as f32;
    let return_x = number(input, "return_x_ratio", -3., 15.)? as f32;
    let height = number(input, "height_ratio", 0.5, 5.)? as f32;
    let z_slope = number(input, "z_slope_ratio", -5., 5.)? as f32;
    let segments = count(input, "segments", 32, 256)?;
    let reverse = input["reverse"].as_bool().ok_or("缺少reverse")?;
    let show_controls = input["show_controls"]
        .as_bool()
        .ok_or("缺少show_controls")?;
    let p = |x: f32, y: f32, z: f32| XYZ::new(x * scale, y * scale, z * scale);
    let mut controls = vec![
        p(0., 0., 0.),
        p(13., height, z_slope),
        p(return_x, height, 2. * z_slope),
        p(end_x, 0., 3. * z_slope),
    ];
    if reverse {
        controls.reverse();
    }
    let curve = ParametricCurve::Bezier {
        control_points: controls.clone(),
    };
    let before = curve.clone();
    let report = curve
        .self_intersections(tolerance)
        .map_err(|e| e.to_string())?;
    let raw = |point: XYZ<f32>| [f64::from(point.x), f64::from(point.y), f64::from(point.z)];
    let draw = |point: XYZ<f32>| {
        [
            f64::from(point.x) / f64::from(scale),
            f64::from(point.y) / f64::from(scale),
            0.,
        ]
    };
    let mut paths = vec![line(
        (0..=segments)
            .map(|n| draw(curve.point_at(n as f32 / segments as f32)))
            .collect(),
        "#2963c3",
    )];
    if show_controls {
        paths.push(line(
            controls.iter().copied().map(draw).collect(),
            "#a0a8b4",
        ));
    }
    let mut hits = line(
        report.intersections.iter().map(|h| draw(h.point)).collect(),
        "#d56b19",
    );
    hits.points_only = true;
    paths.push(hits);
    let summary = json!({
        "demo":"planar-self-query", "precision":"f32", "display_scale_m":scale, "tolerance_m":tolerance,
        "source_unchanged":before==curve, "control_points_m":controls.into_iter().map(raw).collect::<Vec<_>>(),
        "complete_within_tolerance":report.is_complete_within_tolerance(), "visited_regions":report.visited_regions,
        "intersections":report.intersections.iter().map(|h|json!({"point_m":raw(h.point),"t1":h.t1,"t2":h.t2,"kind":format!("{:?}",h.intersection_type)})).collect::<Vec<_>>(),
        "unresolved":report.unresolved.iter().map(|r|json!({"ranges":r.ranges.map(|(a,b)|[a,b]),"reason":format!("{:?}",r.reason)})).collect::<Vec<_>>(),
        "scope":"蓝线为一条原Bezier的XY投影；橙点同时具有两个原生参数。完整无自交只在原单调投影证明成立时给出，其余保未确认范围。闭合首尾不是非邻分支自交证据。计算/回执为m，绘图显式除显示尺度；不是三维自交或全部根数证书。"
    });
    let mut out = Output::plot(summary, paths);
    out.scene.labels = report
        .intersections
        .iter()
        .map(|h| Label {
            point: draw(h.point),
            text: format!("t={:.4} / {:.4}", h.t1, h.t2.unwrap()),
        })
        .collect();
    Ok(out)
}
