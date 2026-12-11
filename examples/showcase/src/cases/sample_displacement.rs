//! 采样行位移消费者：仅解析作者、调用Surface Owner及整理显示，不生成曲面拓扑。
use crate::model::{Frame, Output, Scene, count, line, number};
use rcmg_core::XYZ;
use rcmg_surface::displace_sample_rows;
use serde_json::{Value, json};

fn rows(v: &Value, key: &str) -> Result<Vec<Vec<XYZ<f64>>>, String> {
    let source = v[key]
        .as_array()
        .filter(|r| r.len() <= 16)
        .ok_or("Expected at most 16 rows")?;
    source
        .iter()
        .map(|r| {
            r.as_array()
                .filter(|r| r.len() <= 16)
                .ok_or("Expected at most 16 samples per row")?
                .iter()
                .map(|p| {
                    let xyz = p
                        .as_array()
                        .filter(|p| p.len() == 3)
                        .ok_or("Each sample requires XYZ")?;
                    let mut out = [0.; 3];
                    for (i, x) in xyz.iter().enumerate() {
                        out[i] = x
                            .as_f64()
                            .filter(|x| x.is_finite() && x.abs() <= 1000.)
                            .ok_or("Demo samples must be finite and within ±1000 m")?;
                    }
                    Ok(XYZ::new(out[0], out[1], out[2]))
                })
                .collect()
        })
        .collect()
}
fn coordinates(rows: &[Vec<XYZ<f64>>]) -> Vec<Vec<[f64; 3]>> {
    rows.iter()
        .map(|r| r.iter().map(|p| [p.x, p.y, p.z]).collect())
        .collect()
}
fn preview(rows: &[Vec<XYZ<f64>>], color: &'static str) -> Vec<crate::model::Path> {
    rows.iter()
        .filter(|r| !r.is_empty())
        .map(|r| {
            let mut path = line(r.iter().map(|p| [p.x, p.y, p.z]).collect(), color);
            path.points_only = r.len() == 1;
            path
        })
        .collect()
}
pub fn run(v: &Value) -> Result<Output, String> {
    let points = rows(v, "positions_m")?;
    let deltas = rows(v, "displacements_m")?;
    let factor = number(v, "factor", -2., 2.)?;
    let budget = count(v, "max_records", 0, 4096)?;
    // 位移字段自带长度；倍率无量纲，不把任意输入伪装为单位法向。
    let field: Vec<Vec<_>> = deltas
        .iter()
        .map(|r| r.iter().map(|d| *d * factor).collect())
        .collect();
    let source = coordinates(&points);
    let result = displace_sample_rows(&points, &field, budget, |_| true);
    let initial = Scene {
        dimension: 3,
        lines: preview(&points, "#8e9bae"),
        triangles: vec![],
        labels: vec![],
    };
    let mut scene = initial.clone();
    let summary = match result {
        Ok(moved) => {
            scene.lines.extend(preview(&moved, "#285ed0"));
            for (a, b) in points.iter().flatten().zip(moved.iter().flatten()) {
                if a != b {
                    scene
                        .lines
                        .push(line(vec![[a.x, a.y, a.z], [b.x, b.y, b.z]], "#d4871c"));
                }
            }
            json!({"demo":"sample-displacement","status":"displaced","error_reason":null,
                "result_points_m":coordinates(&moved),"row_lengths":moved.iter().map(Vec::len).collect::<Vec<_>>(),
                "output_points":moved.iter().map(Vec::len).sum::<usize>(),"source_unchanged":source==coordinates(&points)})
        }
        Err(e) => {
            json!({"demo":"sample-displacement","status":"rejected","error_reason":format!("{e:?}"),
            "result_points_m":null,"output_points":0,"source_unchanged":source==coordinates(&points)})
        }
    };
    Ok(Output {
        summary: summary.clone(),
        scene: scene.clone(),
        frames: vec![
            Frame {
                title: "原采样行 / Source samples".into(),
                summary: json!({"source_points_m":source}),
                scene: initial,
            },
            Frame {
                title: "位移结果或明确拒绝 / Displaced or explicitly rejected".into(),
                summary,
                scene,
            },
        ],
    })
}
