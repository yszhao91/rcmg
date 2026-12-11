//! 开放折线圆角：只准备m制点片，显示原Curve结果或明确拒绝原因。
use crate::model::{Frame, Output, Scene, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::fillet_polyline;
use serde_json::{Value, json};

pub fn run(v: &Value) -> Result<Output, String> {
    let raw = v["points_m"].as_array().ok_or("Missing points_m")?;
    if raw.len() > 32 {
        return Err("Demo accepts at most 32 authored points".into());
    }
    let points = raw
        .iter()
        .map(|row| {
            let row = row
                .as_array()
                .filter(|a| a.len() == 3)
                .ok_or("Each point requires XYZ")?;
            let mut a = [0.; 3];
            for (i, x) in row.iter().enumerate() {
                a[i] = x
                    .as_f64()
                    .filter(|x| x.is_finite())
                    .ok_or("Point must be finite")?;
            }
            Ok(XYZ::new(a[0], a[1], a[2]))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let radius = number(v, "radius_m", -1., 10.)?;
    let tolerance = number(v, "chord_tolerance_m", 0., 0.1)?;
    let limit = count(v, "max_output_points", 0, 8192)?;
    let source = points.iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>();
    let initial = Scene {
        // XY平面输入以正视图显示；空间点列仍保留完整三维旋转。
        dimension: if points.iter().all(|p| p.z == 0.) {
            2
        } else {
            3
        },
        lines: vec![line(source.clone(), "#b5bdcc")],
        triangles: vec![],
        labels: vec![],
    };
    let (status, error, result) = match fillet_polyline(&points, radius, tolerance, limit) {
        Ok(points) => ("rounded", None, points),
        Err(error) => ("rejected", Some(format!("{error:?}")), vec![]),
    };
    let summary = json!({"demo":"polyline-fillet","status":status,"error_reason":error,"input_points":points.len(),"output_points":result.len(),"max_output_points":limit,"radius_m":radius,"chord_tolerance_m":tolerance,
        "scope":"Actual open-polyline fillets. Rejected is not an empty successful operation; no implicit closure, self-intersection cleanup or solid rolling-ball fillet."});
    let mut scene = initial.clone();
    if status == "rounded" {
        scene.lines.push(line(
            result.iter().map(|p| [p.x, p.y, p.z]).collect(),
            "#285ed0",
        ));
    }
    Ok(Output {
        summary: summary.clone(),
        scene: scene.clone(),
        frames: vec![
            Frame {
                title: "原始开放折线 / Authored open polyline".into(),
                summary: json!({"input_points":points.len()}),
                scene: initial,
            },
            Frame {
                title: if status == "rounded" {
                    "原核圆角 / Native fillets".into()
                } else {
                    "明确拒绝，原折线保留 / Rejected; source retained".into()
                },
                summary,
                scene,
            },
        ],
    })
}
