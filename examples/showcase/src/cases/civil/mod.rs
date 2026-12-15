//! 工程装配只在此转换为示例帧，参数、约束与实体计算归 CAD。
use super::modeling::snapshot::{brep_feature_scene, pier_scene};
use crate::model::{Frame, Output, Scene};
use rcmg_cad::api::modeling::civil::CivilDesign;
use serde_json::{Value, json};

pub(super) fn run(case: &str, input: &Value) -> Result<Output, String> {
    let mut fields = input.as_object().cloned().ok_or("Expected object")?;
    if fields.contains_key("family") || fields.contains_key("deck") {
        return Err("Use the flat example fields".into());
    }
    fields.insert(
        "family".into(),
        json!(if case == "civil-portal" {
            "portal"
        } else if case == "civil-railway" {
            "railway"
        } else {
            "bridge"
        }),
    );
    if case == "civil-viaduct" {
        let mut deck = json!({});
        for name in ["span_count", "span_m", "bridge_type", "rise_ratio"] {
            if let Some(v) = fields.remove(name) {
                deck[name] = v;
            }
        }
        fields.insert("deck".into(), deck);
    }
    let design: CivilDesign =
        serde_json::from_value(Value::Object(fields)).map_err(|e| e.to_string())?;
    let assembled = design.build()?;
    let mut scene = Scene {
        dimension: 3,
        lines: vec![],
        triangles: vec![],
        labels: vec![],
    };
    let mut frames = Vec::new();
    let mut parts = assembled.bodies.into_iter().enumerate().peekable();
    for (title, end) in assembled.stages {
        while let Some((_, (name, body))) = parts.next_if(|(i, _)| *i < end) {
            let mut mesh = if name.ends_with("/stem") || name.contains("/shaft-") {
                pier_scene(
                    &body,
                    assembled.summary["height_m"]
                        .as_f64()
                        .ok_or("Missing height")? as f32,
                )?
            } else {
                brep_feature_scene(&body)?
            };
            scene.lines.append(&mut mesh.lines);
            scene.triangles.append(&mut mesh.triangles);
        }
        frames.push(Frame {
            title: title.into(),
            summary: json!({"components":end}),
            scene: scene.clone(),
        });
    }
    let mut summary = assembled.summary;
    summary["demo"] = json!(case);
    Ok(Output {
        scene,
        frames,
        summary,
    })
}
