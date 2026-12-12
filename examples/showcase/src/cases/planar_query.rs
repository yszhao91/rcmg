//! 两页分别展示Line关系与Bezier多根候选；仅装配输入、原Owner查询和显示缩放。
use crate::model::{Label, Output, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use serde_json::{Value, json};

pub fn run(input: &Value, bezier: bool) -> Result<Output, String> {
    let exponent = number(input, "scale_exponent", -12., 12.)?;
    let scale = 10.0_f64.powf(exponent) as f32;
    let tolerance = scale * number(input, "tolerance_ratio", 1e-12, 0.01)? as f32;
    let z = scale * number(input, "z_offset_ratio", -20., 20.)? as f32;
    let segments = count(input, "segments", 16, 256)?;
    let reverse = input["reverse"].as_bool().ok_or("缺少reverse")?;
    let p = |x: f64, y: f64, z: f32| {
        XYZ::new(
            (x * f64::from(scale)) as f32,
            (y * f64::from(scale)) as f32,
            z,
        )
    };
    let (first, mut second, first_controls, mut second_controls) = if bezier {
        let bend = number(input, "bend_ratio", -1., 5.)?;
        let x = number(input, "cut_x_ratio", -2., 2.)?;
        let points = vec![
            p(-1., -1., 0.),
            p(bend, -0.5, 0.),
            p(-bend, 0.5, 0.),
            p(1., 1., 0.),
        ];
        let ends = [p(x, -2., z), p(x, 2., z)];
        (
            ParametricCurve::Bezier {
                control_points: points.clone(),
            },
            ParametricCurve::Line {
                start: ends[0],
                end: ends[1],
            },
            points,
            ends.to_vec(),
        )
    } else {
        let angle = number(input, "angle_degrees", 0., 180.)?.to_radians();
        let x = number(input, "offset_x_ratio", -2., 2.)?;
        let y = number(input, "offset_y_ratio", -2., 2.)?;
        let a = [p(-1., 0., 0.), p(1., 0., 0.)];
        let b = [
            p(x - angle.cos(), y - angle.sin(), z),
            p(x + angle.cos(), y + angle.sin(), z),
        ];
        (
            ParametricCurve::Line {
                start: a[0],
                end: a[1],
            },
            ParametricCurve::Line {
                start: b[0],
                end: b[1],
            },
            a.to_vec(),
            b.to_vec(),
        )
    };
    if reverse {
        if let ParametricCurve::Line { start, end } = &mut second {
            core::mem::swap(start, end);
        }
        second_controls.reverse();
    }
    let before = (first.clone(), second.clone());
    let report = first
        .intersections_with(&second, tolerance)
        .map_err(|e| e.to_string())?;
    let raw = |point: XYZ<f32>| [f64::from(point.x), f64::from(point.y), f64::from(point.z)];
    let draw = |point: XYZ<f32>| {
        [
            f64::from(point.x) / f64::from(scale),
            f64::from(point.y) / f64::from(scale),
            0.,
        ]
    };
    let sample = |curve: &ParametricCurve| {
        (0..=segments)
            .map(|n| draw(curve.point_at(n as f32 / segments as f32)))
            .collect()
    };
    let mut paths = vec![
        line(sample(&first), "#2963c3"),
        line(sample(&second), "#637082"),
    ];
    let mut markers = line(
        report
            .intersections
            .iter()
            .map(|hit| draw(hit.point))
            .collect(),
        "#d56b19",
    );
    markers.points_only = true;
    paths.push(markers);
    let summary = json!({
        "demo":if bezier{"planar-bezier-query"}else{"planar-line-query"},"precision":"f32",
        "scale_m":scale,"display_scale_m":scale,"tolerance_m":tolerance,
        "first_control_points_m":first_controls.into_iter().map(raw).collect::<Vec<_>>(),
        "second_control_points_m":second_controls.into_iter().map(raw).collect::<Vec<_>>(),
        "source_unchanged":before==(first,second),"complete_within_tolerance":report.is_complete_within_tolerance(),
        "visited_regions":report.visited_regions,
        "intersections":report.intersections.iter().map(|hit|json!({"point_m":raw(hit.point),"t1":hit.t1,"t2":hit.t2,"kind":format!("{:?}",hit.intersection_type)})).collect::<Vec<_>>(),
        "unresolved":report.unresolved.iter().map(|region|json!({"ranges":region.ranges.map(|(a,b)|[a,b]),"reason":format!("{:?}",region.reason)})).collect::<Vec<_>>(),
        "scope":"原生f32的XY投影；原始坐标与容差m，画布1单位=display_scale_m米。蓝=第一来源，灰=第二来源，橙=原查询结果。Line重叠端点不等于完整重合域；Bezier保留原生未认证范围，空候选不证明无交。不是三维相交、根数或CAD拓扑证书。"
    });
    let mut out = Output::plot(summary, paths);
    out.scene.labels = report
        .intersections
        .iter()
        .enumerate()
        .map(|(index, hit)| Label {
            point: draw(hit.point),
            text: format!("{} · t={:.4}", index + 1, hit.t1),
        })
        .collect();
    Ok(out)
}
