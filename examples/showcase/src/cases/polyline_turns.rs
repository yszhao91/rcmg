//! 转角加权位移示例：显式开闭路径、参考方向及预算；计算全部交给Curve。
use crate::model::{Frame, Output, Scene, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::{OffsetDirection, PolylinePath, PolylinePathLimits, displace_polyline_turns};
use serde_json::{Value, json};

pub fn run(v: &Value) -> Result<Output, String> {
    let points = super::sample_geometry::points(v, "points_m", 64)?;
    let xyz: Vec<_> = points.iter().map(|p| XYZ::new(p[0], p[1], p[2])).collect();
    let reference = super::sample_geometry::point(&v["reference_direction"])?;
    let reference = XYZ::new(reference[0], reference[1], reference[2]);
    let direction = match v["normal_policy"].as_str() {
        Some("cross") => OffsetDirection::CrossTangent(reference),
        Some("projected") => OffsetDirection::ProjectedReference(reference),
        _ => return Err("normal_policy must be cross or projected".into()),
    };
    let d = number(v, "distance_m", -2., 2.)?;
    let gain = number(v, "turn_gain", -2., 2.)?;
    let budget = count(v, "max_output_points", 0, 1024)?;
    let result = PolylinePath::borrowed(&xyz, 0., PolylinePathLimits::default())
        .map_err(|e| format!("Path: {e:?}"))
        .and_then(|path| {
            displace_polyline_turns(&path, d, gain, direction, budget, |_| true)
                .map_err(|e| format!("{e:?}"))
        });
    let source = Scene {
        dimension: if points.iter().all(|p| p[2] == 0.) {
            2
        } else {
            3
        },
        lines: vec![line(points.clone(), "#8796ac")],
        triangles: vec![],
        labels: vec![],
    };
    let mut scene = source.clone();
    let summary = match result {
        Ok(moved) => {
            let moved: Vec<_> = moved.iter().map(|p| [p.x, p.y, p.z]).collect();
            scene.lines.push(line(moved.clone(), "#285ed0"));
            for (&a, &b) in points.iter().zip(&moved) {
                scene.lines.push(line(vec![a, b], "#d4871c"));
            }
            json!({"demo":"polyline-turns","status":"displaced","result_points_m":moved,
                "source_unchanged":true,"error_reason":null,"distance_m":d,"turn_gain":gain,
                "scope":"Dimensionless turn weighting; not continuous curvature or cleaned equidistant contour"})
        }
        Err(e) => json!({"demo":"polyline-turns","status":"rejected","error_reason":e,
            "result_points_m":null,"source_unchanged":true}),
    };
    Ok(Output {
        summary: summary.clone(),
        scene: scene.clone(),
        frames: vec![
            Frame {
                title: "原折线 / Source path".into(),
                summary: json!({"source_points_m":points}),
                scene: source,
            },
            Frame {
                title: "转角加权位移 / Turn-weighted displacement".into(),
                summary,
                scene,
            },
        ],
    })
}
