//! 近接触方盒的作者/实际f32数据及解析体积对照；不在显示层生成布尔答案。
use super::{boolean_details, exact_boolean::cuboid};
use crate::model::{Frame, Output, number};
use rcmg_cad::api::kernel::boolean::*;
use rcmg_geometry::AABB;
use rcmg_topo::BRepTopology;
use serde_json::{Value, json};

fn bounds(t: &BRepTopology) -> AABB {
    AABB::from_points(&t.vertices.iter().map(|v| v.point).collect::<Vec<_>>())
}
pub fn run(v: &Value) -> Result<Output, String> {
    let origin = number(v, "origin_x_m", -1e5, 1e5)?;
    let s = number(v, "scale_m", 0.5, 4.)?;
    let gap = number(v, "gap_m", -0.1, 0.1)?;
    let tolerance = number(v, "geometric_tolerance_m", 1e-8, 1e-3)? as f32;
    let op = match v["operation"].as_str() {
        Some("union") => ExactBooleanOperation::Union,
        Some("intersection") => ExactBooleanOperation::Intersection,
        Some("difference") => ExactBooleanOperation::Difference,
        Some("xor") => ExactBooleanOperation::SymmetricDifference,
        _ => return Err("Unknown Boolean operation".into()),
    };
    let a = cuboid(
        [origin as f32, 0., 0.],
        [(2. * s) as f32, (2. * s) as f32, s as f32],
        0.,
    )?;
    let b = cuboid(
        [(origin + 2. * s + gap) as f32, 0., 0.],
        [(2. * s) as f32, (2. * s) as f32, s as f32],
        0.,
    )?;
    let aa = bounds(&a);
    let bb = bounds(&b);
    let stored_gap = bb.min.x as f64 - aa.max.x as f64;
    let ulp = (bb.min.x.next_up() - bb.min.x) as f64;
    let options = ExactAnalyticBooleanPipelineOptions {
        geometric_tolerance: tolerance,
        ..ExactAnalyticBooleanPipelineOptions::default()
    };
    let mut frames = vec![Frame {
        title: "作者输入与存储 / Authored and stored".into(),
        summary: json!({"authored_gap_m":gap,"stored_gap_m":stored_gap,"f32_spacing_m":ulp}),
        scene: boolean_details::operands(&a, core::slice::from_ref(&b))?,
    }];
    let result = execute_brep_boolean(&a, &b, op, options)
        .map_err(|e| format!("Precision fixture: {e:?}"))?;
    let (mut receipt, scene) = boolean_details::describe(&result)?;
    // 此轴对齐夹具的独立公式只用于验收对照；几何结果始终取自CAD Owner。
    let volume = |a: &AABB| {
        (a.max.x as f64 - a.min.x as f64)
            * (a.max.y as f64 - a.min.y as f64)
            * (a.max.z as f64 - a.min.z as f64)
    };
    let overlap = (aa.max.x as f64).min(bb.max.x as f64) - (aa.min.x as f64).max(bb.min.x as f64);
    let intersection = overlap.max(0.)
        * ((aa.max.y as f64).min(bb.max.y as f64) - (aa.min.y as f64).max(bb.min.y as f64)).max(0.)
        * ((aa.max.z as f64).min(bb.max.z as f64) - (aa.min.z as f64).max(bb.min.z as f64)).max(0.);
    let oracle = |a: f64, b: f64, i: f64| match op {
        ExactBooleanOperation::Union => a + b - i,
        ExactBooleanOperation::Intersection => i,
        ExactBooleanOperation::Difference => a - i,
        ExactBooleanOperation::SymmetricDifference => a + b - 2. * i,
    };
    let authored = oracle(4. * s.powi(3), 4. * s.powi(3), (-gap).max(0.) * 2. * s * s);
    let stored = oracle(volume(&aa), volume(&bb), intersection);
    receipt["authored_axis_volume_m3"] = json!(authored);
    receipt["stored_axis_volume_m3"] = json!(stored);
    receipt["volume_error_to_stored_m3"] =
        json!(receipt["volume_m3"].as_f64().ok_or("Missing mass")? - stored);
    frames.push(Frame {
        title: "实际布尔 / Actual Boolean".into(),
        summary: receipt.clone(),
        scene: scene.clone(),
    });
    Ok(Output {
        scene,
        frames,
        summary: json!({"demo":"boolean-precision","operation":v["operation"],"authored_gap_m":gap,"stored_gap_m":stored_gap,"gap_quantization_error_m":stored_gap-gap,"f32_spacing_m":ulp,"geometric_tolerance_m":tolerance,"final":receipt,
  "scope":"Explicit f32 B-Rep storage. Boundary integration is f64 after storage; it cannot recover discarded input precision. Analytic volumes are axis-aligned diagnostics, not a substitute Boolean kernel or general accuracy certificate."}),
    })
}
