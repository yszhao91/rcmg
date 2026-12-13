//! 复合壳体连续加工：只构造操作数并调用CAD唯一布尔Owner，不实现第二套内核。
use super::{boolean_details, exact_boolean::cuboid};
use crate::model::{Frame, Output, count, number};
use rcmg_cad::api::{kernel::boolean::*, modeling::primitives::*};
use rcmg_core::XYZ;
use serde_json::{Value, json};

pub fn run(value: &Value) -> Result<Output, String> {
    let finish = match value.get("finish") {
        None => "none",
        Some(value) => value
            .as_str()
            .filter(|value| ["none", "union", "intersection", "difference"].contains(value))
            .ok_or("Unknown housing finish operation")?,
    };
    let scale = number(value, "scale", 0.5, 2.)? as f32;
    let tolerance = if value.get("geometric_tolerance_m").is_some() {
        number(value, "geometric_tolerance_m", 1e-6, 1e-4)? as f32
    } else {
        1e-6
    };
    let wall = number(value, "wall_m", 0.15, 0.35)? as f32 * scale;
    let radius = number(value, "radius_m", 0.08, 0.25)? as f32 * scale;
    let rows = count(value, "rows", 1, 3)?;
    let columns = count(value, "columns", 1, 3)?;
    let ports = value["side_ports"]
        .as_bool()
        .ok_or("side_ports must be boolean")?;
    let [width, depth, height] = [4. * scale, 3. * scale, 1.5 * scale];
    let mut current = cuboid([0.; 3], [width, depth, height], 0.)?;
    let cavity = cuboid(
        [wall, wall, wall],
        [width - 2. * wall, depth - 2. * wall, height],
        0.,
    )?;
    let mut tools = vec![("内腔 / Cavity".to_string(), cavity)];
    for row in 0..rows {
        for column in 0..columns {
            let x = wall + (column + 1) as f32 * (width - 2. * wall) / (columns + 1) as f32;
            let y = wall + (row + 1) as f32 * (depth - 2. * wall) / (rows + 1) as f32;
            let hole = ExactPrimitiveFactory::cylinder(
                XYZ::new(x, y, -wall),
                XYZ::new(0., 0., 1.),
                radius,
                3. * wall,
                ExactPrimitiveOptions::default(),
            )
            .map_err(|error| format!("Floor cutter: {error:?}"))?;
            tools.push((
                format!("底板孔 {} / Floor hole {}", tools.len(), tools.len()),
                hole,
            ));
        }
    }
    if ports {
        let port = ExactPrimitiveFactory::cylinder(
            XYZ::new(-wall, depth * 0.5, height * 0.6),
            XYZ::new(1., 0., 0.),
            radius,
            width + 2. * wall,
            ExactPrimitiveOptions::default(),
        )
        .map_err(|error| format!("Side cutter: {error:?}"))?;
        tools.push(("贯穿两侧壁 / Both side walls".into(), port));
    }
    let options = ExactAnalyticBooleanPipelineOptions {
        geometric_tolerance: tolerance,
        ..Default::default()
    };
    let before = boolean_details::operands(&current, tools.iter().map(|(_, tool)| tool))?;
    let mut frames = vec![Frame {
        title: "毛坯与加工刀具 / Blank and machining tools".into(),
        summary: json!({"dimensions_m":[width,depth,height],"wall_m":wall,"radius_m":radius}),
        scene: before,
    }];
    let mut expected = width as f64 * depth as f64 * height as f64;
    let mut receipts = Vec::new();
    for (index, (label, tool)) in tools.iter().enumerate() {
        let result =
            execute_brep_boolean(&current, tool, ExactBooleanOperation::Difference, options)
                .map_err(|error| format!("Housing step {index} ({label}): {error:?}"))?;
        let (mut receipt, scene) = boolean_details::describe(&result)?;
        expected -= if index == 0 {
            (width - 2. * wall) as f64 * (depth - 2. * wall) as f64 * (height - wall) as f64
        } else {
            let walls = if index > rows * columns { 2. } else { 1. };
            walls * core::f64::consts::PI * (radius as f64).powi(2) * wall as f64
        };
        receipt["analytic_volume_m3"] = json!(expected);
        receipt["volume_error_m3"] =
            json!(receipt["volume_m3"].as_f64().ok_or("Missing mass")? - expected);
        frames.push(Frame {
            title: label.clone(),
            summary: receipt.clone(),
            scene,
        });
        receipts.push(receipt);
        current = result.topology;
    }
    if finish != "none" {
        let operation = match finish {
            "union" => ExactBooleanOperation::Union,
            "intersection" => ExactBooleanOperation::Intersection,
            "difference" => ExactBooleanOperation::Difference,
            _ => return Err("Unknown housing finish operation".into()),
        };
        // 壳体和孔布局关于X中面对称；独立解析交体积为前一步体积的一半。
        let dimensions = [width * 0.6, depth + 2. * wall, height + 2. * wall];
        let tool = cuboid([width * 0.5, -wall, -wall], dimensions, 0.)?;
        frames.push(Frame {
            title: "复合实体与最终刀具 / Composite solid and final tool".into(),
            summary: json!({"operation":finish}),
            scene: boolean_details::operands(&current, core::iter::once(&tool))?,
        });
        let result = execute_brep_boolean(&current, &tool, operation, options)
            .map_err(|error| format!("Housing final {finish}: {error:?}"))?;
        let (mut receipt, scene) = boolean_details::describe(&result)?;
        expected *= 0.5;
        if finish == "union" {
            expected += dimensions.iter().map(|v| *v as f64).product::<f64>();
        }
        receipt["analytic_volume_m3"] = json!(expected);
        receipt["volume_error_m3"] =
            json!(receipt["volume_m3"].as_f64().ok_or("Missing mass")? - expected);
        frames.push(Frame {
            title: format!("最终{finish} / Composite Boolean"),
            summary: receipt.clone(),
            scene,
        });
        receipts.push(receipt);
        current = result.topology;
    }
    let coordinate = current
        .vertices
        .iter()
        .map(|v| v.point.x.abs().max(v.point.y.abs()).max(v.point.z.abs()))
        .fold(0., f32::max);
    let spacing = coordinate.next_up() - coordinate;
    let last = frames.last().ok_or("Missing housing result")?;
    let scene = last.scene.clone();
    let final_summary = last.summary.clone();
    Ok(Output {
        scene,
        frames,
        summary: json!({"demo":"boolean-housing","dimensions_m":[width,depth,height],"wall_m":wall,"radius_m":radius,
            "floor_holes":rows*columns,"side_ports":ports,"finish":finish,"steps":receipts,"final":final_summary,
            "geometric_tolerance_m":tolerance,"maximum_vertex_coordinate_m":coordinate,"f32_vertex_spacing_m":spacing,
            "scope":"Real sequential CAD differences on the previous composite B-Rep; f32 geometry, approximate boundary mass. No frontend Boolean kernel."}),
    })
}
