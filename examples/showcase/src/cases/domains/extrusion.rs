use crate::model::*;
use serde_json::{Value, json};

/// 原失败可见的离散 CAD 拉伸，不宣称完整精确 B-Rep 特征链。
pub fn extrusion(v: &Value) -> Result<Output, String> {
    let width = number(v, "width", 0.1, 10.)? as f32;
    let height = number(v, "height", 0.1, 10.)? as f32;
    let distance = number(v, "distance", -10., 10.)? as f32;
    let profile = rcmg_cad::Profile::rectangle(width, height);
    let result = rcmg_cad::try_extrude(&profile, distance).map_err(|e| e.to_string())?;
    let triangles = result
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| {
            [
                xyz(result.vertices[t[0]]),
                xyz(result.vertices[t[1]]),
                xyz(result.vertices[t[2]]),
            ]
        })
        .collect();
    Ok(Output::mesh(
        json!({"vertices":result.vertices.len(),"triangles":result.indices.len()/3,"analytic_volume":width*height*distance.abs(),"scope":"Discrete profile extrusion"}),
        triangles,
        vec![],
    ))
}
