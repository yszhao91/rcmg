//! 原路径泛型内核的原生/WASM消费者；JSON边界直接使用XYZ<f64>。
use crate::model::{Output, array64, count, line, number};
use rcmg_core::XYZ;
use rcmg_curve::{PolylinePath, PolylinePathLimits};
use serde_json::{Value, json};

pub fn run(v: &Value) -> Result<Output, String> {
    let flat = array64(
        v,
        "points_m",
        v.get("points_m")
            .and_then(Value::as_array)
            .map_or(0, Vec::len),
    )?;
    if flat.len() < 6 || flat.len() > 192 || !flat.len().is_multiple_of(3) {
        return Err("points_m requires 2..64 XYZ points".into());
    }
    let points = flat
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| XYZ::new(p[0], p[1], p[2]))
        .collect::<Vec<_>>();
    let path = PolylinePath::borrowed(
        &points,
        0.,
        PolylinePathLimits {
            max_points: 64,
            max_output_samples: 256,
        },
    )
    .map_err(|e| e.to_string())?;
    let start = number(v, "start_m", 0., path.total_length_m())?;
    let end = number(v, "end_m", 0., path.total_length_m())?;
    let segments = count(v, "segments", 1, 255)?;
    let selected = path.slice(start, end).map_err(|e| e.to_string())?;
    let sampled = path.resample(segments).map_err(|e| e.to_string())?;
    let coords = |p: XYZ<f64>| [p.x, p.y, p.z];
    let lines = vec![
        line(points.iter().copied().map(coords).collect(), "#9aa3ad"),
        line(
            selected.iter().map(|s| coords(s.position_m)).collect(),
            "#148563",
        ),
    ];
    let summary = json!({"scalar":"f64","total_length_m":path.total_length_m(),"stations_m":path.stations_m(),
        "slice":selected.iter().map(|s|json!({"position_m":coords(s.position_m),"distance_m":s.distance_m,"segment":s.segment_index,"parameter":s.segment_parameter})).collect::<Vec<_>>(),
        "sampled_distances_m":sampled.iter().map(|s|s.distance_m).collect::<Vec<_>>()});
    let labels = sampled
        .iter()
        .map(|s| crate::model::Label {
            point: coords(s.position_m),
            text: format!("{:.3} m", s.distance_m),
        })
        .collect();
    Ok(Output::mesh(summary, vec![], lines).with_labels(labels))
}
