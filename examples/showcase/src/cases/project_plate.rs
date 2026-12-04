//! 安装底板工作流：原尺寸约束求解 → 精确毛坯 → 多槽布尔 → 质量与拓扑回执。
use super::{
    exact_boolean::cuboid, geometric, modeling::snapshot::brep_feature_scene as brep_scene,
};
use crate::model::{Frame, Output, count, number};
use rcmg_cad::api::{analysis::measurement::*, kernel::boolean::*};
use serde_json::{Value, json};

pub fn run(v: &Value) -> Result<Output, String> {
    let width = number(v, "width_m", 0.4, 2.)?;
    let height = number(v, "height_m", 0.3, 1.5)?;
    let thickness = number(v, "thickness_m", 0.01, 0.1)? as f32;
    let slots = count(v, "slot_count", 1, 4)?;
    let border = number(v, "border_fraction", 0.1, 0.25)? as f32;
    let fraction = number(v, "slot_width_fraction", 0.03, 0.08)? as f32;
    let mut sketch = geometric::system(
        "rectangle",
        &json!({"scale":1,"perturbation":0.08,
        "iterations":200,"method":"auto","target_width_m":width,"target_height_m":height}),
    )?;
    if sketch.summary["converged"] != true {
        return Err("Dimensional sketch did not converge".into());
    }
    // 几何输入来自求解后的原参数，不能用目标尺寸绕过真实解算链。
    let w = sketch.summary["after_parameters"][1][0]
        .as_f64()
        .ok_or("Missing solved width")? as f32;
    let h = sketch.summary["after_parameters"][3][1]
        .as_f64()
        .ok_or("Missing solved height")? as f32;
    for frame in &mut sketch.frames {
        frame.scene.dimension = 3;
    }
    let mut frames = sketch.frames;
    let mut current = cuboid([0.; 3], [w, h, thickness], 0.)?;
    frames.push(Frame {
        title: "生成毛坯 / Blank plate".into(),
        summary: json!({"dimensions_m":[w,h,thickness]}),
        scene: brep_scene(&current)?,
    });
    let mut receipts = vec![];
    for index in 0..slots {
        let x = w * border + w * (1. - 2. * border) * (index + 1) as f32 / (slots + 1) as f32;
        let cutter = cuboid(
            [x - w * fraction * 0.5, h * border, -thickness],
            [w * fraction, h * (1. - 2. * border), thickness * 3.],
            0.,
        )?;
        let result = execute_brep_boolean(
            &current,
            &cutter,
            ExactBooleanOperation::Difference,
            ExactAnalyticBooleanPipelineOptions::default(),
        )
        .map_err(|e| format!("Slot {}: {e:?}", index + 1))?;
        let mass =
            compute_exact_mass_properties(&result.topology, ExactMassPropertiesOptions::default())
                .map_err(|e| format!("Plate mass: {e:?}"))?;
        let receipt = json!({"volume_m3":mass.volume,"solids":result.topology.solids.len(),
            "shells":result.topology.shells.len(),"faces":result.topology.faces.len(),"edges":result.topology.edges.len(),
            "faces_with_holes":result.topology.faces.iter().filter(|f| !f.inner_loops.is_empty()).count(),
            "inner_loops":result.topology.faces.iter().map(|f| f.inner_loops.len()).sum::<usize>(),
            "coplanar_partition_edges":result.topology.planar_partition_edges().into_iter().filter(|v| *v).count(),
            "strategy":format!("{:?}",result.strategy),"audit_present":result.audit.is_some()});
        frames.push(Frame {
            title: format!("加工槽 {} / Slot {}", index + 1, index + 1),
            summary: receipt.clone(),
            scene: brep_scene(&result.topology)?,
        });
        receipts.push(receipt);
        current = result.topology;
    }
    let scene = frames.last().ok_or("Missing plate result")?.scene.clone();
    Ok(Output {
        summary: json!({"workflow":"constraint → blank → exact Boolean → mass properties",
        "sketch":sketch.summary,"dimensions_m":[w,h,thickness],"steps":receipts,"slot_kind":"rectangular_through_hole",
        "scope":"Computational workflow, not App author history or manufacturing certification"}),
        scene,
        frames,
    })
}
