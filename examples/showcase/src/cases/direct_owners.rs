//! 直接Owner的真实原生/WASM消费者；只构造输入和显示结果，不复制求值/网格算法。
use crate::model::{Output, array64, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::{CurveKind, CurveSegment};
use rcmg_game::railway::{RailwayTrackLimits, RailwayTrackOptions, generate_railway_track};
use serde_json::{Value, json};

fn points(v: &Value, key: &str, minimum: usize, maximum: usize) -> Result<Vec<XYZ<f64>>, String> {
    let len = v[key].as_array().map_or(0, Vec::len);
    if !len.is_multiple_of(3) || len < minimum * 3 || len > maximum * 3 {
        return Err(format!("{key}需要{minimum}..={maximum}个XYZ坐标"));
    }
    Ok(array64(v, key, len)?
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| XYZ::new(p[0], p[1], p[2]))
        .collect())
}

pub fn curve(v: &Value) -> Result<Output, String> {
    let controls = points(v, "controls_m", 2, 4)?;
    let kind: CurveKind = serde_json::from_value(v["kind"].clone()).map_err(|e| e.to_string())?;
    let count = count(v, "segments", 1, 127)?;
    let segment = CurveSegment::<f64>::new(kind, &controls)?;
    let parameters = (0..=count)
        .map(|i| i as f64 / count as f64)
        .collect::<Vec<_>>();
    let samples = segment.sample(&parameters)?;
    let coords = |p: &XYZ<f64>| [p.x, p.y, p.z];
    let mut lines = if kind == CurveKind::CubicHermite {
        // Hermite切向是相对向量，不能当作世界位置显示。
        vec![
            line(
                vec![coords(&controls[0]), coords(&(controls[0] + controls[1]))],
                "#a2afc5",
            ),
            line(
                vec![coords(&controls[2]), coords(&(controls[2] + controls[3]))],
                "#a2afc5",
            ),
        ]
    } else {
        vec![line(controls.iter().map(coords).collect(), "#a2afc5")]
    };
    lines.push(line(samples.iter().map(coords).collect(), "#148563"));
    Ok(Output::mesh(
        json!({"kind":v["kind"],"unit":"m","precision":"f64","samples":samples.iter().map(coords).collect::<Vec<_>>()}),
        vec![],
        lines,
    ))
}

pub fn railway(v: &Value) -> Result<Output, String> {
    let controls = points(v, "points_m", 2, 64)?;
    let path = controls
        .iter()
        .map(|p| XYZ::new(p.x as f32, p.y as f32, p.z as f32))
        .collect::<Vec<_>>();
    let options = RailwayTrackOptions {
        sleeper_spacing: number(v, "sleeper_spacing_m", 0.1, 4.)? as f32,
        chunk_length: number(v, "chunk_length_m", 0.5, 64.)? as f32,
        ..Default::default()
    };
    let result = generate_railway_track(
        &path,
        options,
        RailwayTrackLimits {
            max_path_points: 64,
            max_sleepers: 128,
            max_chunks: 32,
            max_vertices_per_mesh: 20000,
        },
    )
    .map_err(|e| e.to_string())?;
    let triangles = result
        .chunks
        .iter()
        .flat_map(|c| [&c.rails, &c.sleepers])
        .flat_map(|mesh| {
            mesh.triangles
                .iter()
                .map(move |tri| tri.map(|i| mesh.vertices[i].map(f64::from)))
        })
        .collect();
    let chunks = result
        .chunks
        .iter()
        .map(|c| {
            json!({"start_m":c.start_distance,"end_m":c.end_distance,
        "rail_fingerprint":rcmg_mesh::mesh_content_fingerprint(&c.rails).to_string(),
        "sleeper_fingerprint":rcmg_mesh::mesh_content_fingerprint(&c.sleepers).to_string()})
        })
        .collect::<Vec<_>>();
    Ok(Output::mesh(
        json!({"unit":"m","total_length_m":result.total_length,"sleeper_count":result.sleeper_count,"chunks":chunks,"gpu_lod":false}),
        triangles,
        vec![line(
            controls.iter().map(|p| [p.x, p.y, p.z]).collect(),
            "#d65f38",
        )],
    ))
}
