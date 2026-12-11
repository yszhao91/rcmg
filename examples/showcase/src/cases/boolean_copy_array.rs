//! 原型真实几何复制后逐孔差集；数组与体积公式仅为示例输入/独立诊断。
use super::{boolean_details, exact_boolean::cuboid};
use crate::model::{Frame, Output, count, number};
use rcmg_cad::api::{kernel::boolean::*, modeling::primitives::*};
use rcmg_cad::{ExactRigidTransform, try_transform_brep_rigid};
use rcmg_core::XYZ;
use serde_json::{Value, json};

pub fn run(v: &Value) -> Result<Output, String> {
    let rows = count(v, "rows", 1, 3)?;
    let columns = count(v, "columns", 1, 3)?;
    let pitch = number(v, "pitch_m", 0.3, 3.)? as f32;
    let height = number(v, "thickness_m", 0.05, 0.5)? as f32;
    let radius = number(v, "radius_fraction", 0.1, 0.35)? as f32 * pitch;
    let shape = v["shape"].as_str().ok_or("Missing cutter shape")?;
    let options = ExactAnalyticBooleanPipelineOptions::default();
    let prototype = match shape {
        "cylinder" => ExactPrimitiveFactory::cylinder(
            XYZ::new(0., 0., -height),
            XYZ::new(0., 0., 1.),
            radius,
            3. * height,
            ExactPrimitiveOptions::default(),
        )
        .map_err(|e| format!("Cylinder prototype: {e:?}"))?,
        "rectangle" => cuboid(
            [-radius, -radius, -height],
            [2. * radius, 2. * radius, 3. * height],
            0.,
        )?,
        _ => return Err("Unknown copied cutter shape".into()),
    };
    let width = (columns + 1) as f32 * pitch;
    let depth = (rows + 1) as f32 * pitch;
    let mut current = cuboid([0.; 3], [width, depth, height], 0.)?;
    let mut tools = Vec::with_capacity(rows * columns);
    let mut copies = vec![];
    for row in 0..rows {
        for col in 0..columns {
            let translation = XYZ::new((col + 1) as f32 * pitch, (row + 1) as f32 * pitch, 0.);
            let transform = ExactRigidTransform::new(translation, [0., 0., 0., 1.])
                .map_err(|e| e.to_string())?;
            tools.push(
                try_transform_brep_rigid(&prototype, transform, options.geometric_tolerance)
                    .map_err(|e| e.to_string())?,
            );
            copies.push([translation.x, translation.y, translation.z]);
        }
    }
    let mut frames = vec![Frame {
        title: "原型的几何复制 / Geometry copies".into(),
        summary: json!({"copy_count":tools.len(),"translations_m":copies}),
        scene: boolean_details::operands(&current, &tools)?,
    }];
    let cross_section = if shape == "cylinder" {
        core::f64::consts::PI * (radius as f64).powi(2)
    } else {
        4. * (radius as f64).powi(2)
    };
    let blank_volume = width as f64 * depth as f64 * height as f64;
    let mut receipts = vec![];
    for (i, tool) in tools.iter().enumerate() {
        let result =
            execute_brep_boolean(&current, tool, ExactBooleanOperation::Difference, options)
                .map_err(|e| format!("Copied cutter {}: {e:?}", i + 1))?;
        let (mut receipt, scene) = boolean_details::describe(&result)?;
        let expected = blank_volume - (i + 1) as f64 * cross_section * height as f64;
        receipt["analytic_volume_m3"] = json!(expected);
        receipt["volume_error_m3"] =
            json!(receipt["volume_m3"].as_f64().ok_or("Missing mass")? - expected);
        receipt["processed_copies"] = json!(i + 1);
        frames.push(Frame {
            title: format!("加工孔 {} / Hole {}", i + 1, i + 1),
            summary: receipt.clone(),
            scene,
        });
        receipts.push(receipt);
        current = result.topology;
    }
    let last = frames.last().ok_or("Missing copy result")?;
    Ok(Output {
        scene: last.scene.clone(),
        summary: json!({"demo":"boolean-copy-array","shape":shape,"copy_count":tools.len(),"translations_m":copies,
  "plate_dimensions_m":[width,depth,height],"cutter_radius_m":if shape=="cylinder"{Some(radius)}else{None},"cutter_half_width_m":if shape=="rectangle"{Some(radius)}else{None},"geometric_tolerance_m":options.geometric_tolerance,
  "final":last.summary,"steps":receipts,"scope":"Actual rigid geometry copies and CAD Boolean; not App definition instancing. Analytic disjoint-hole volume is a diagnostic, not the result kernel. f32 storage, approximate boundary mass integration."}),
        frames,
    })
}
