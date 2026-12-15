//! 齿形法兰与复合刀具。示例仅组装米制作者输入，实体运算、质量和显示均使用原 CAD 路径。
use super::boolean_details;
use crate::model::{Frame, Output, count, number};
use rcmg_cad::api::{kernel::boolean::*, modeling::primitives::*};
use rcmg_cad::{
    ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, append_brep, extrude_exact_regions,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry};
use serde_json::{Value, json};
use std::f64::consts::TAU;

/// 由一齿内的节距分数及半径（m）定义逆时针直边轮廓，不作为传动齿形设计。
fn prism(
    name: &str,
    teeth: usize,
    profile: &[(f64, f64)],
    z: f32,
    height: f32,
) -> Result<BRepTopology, String> {
    let points: Vec<_> = (0..teeth)
        .flat_map(|i| {
            profile.iter().map(move |&(phase, r)| {
                let (sin, cos) = (TAU * (i as f64 + phase) / teeth as f64).sin_cos();
                XYZ::new((cos * r) as f32, (sin * r) as f32, z)
            })
        })
        .collect();
    let edges = points
        .iter()
        .enumerate()
        .map(|(i, &start)| {
            let end = points[(i + 1) % points.len()];
            ExactProfileEdge {
                source_name: format!("{name}-{i}"),
                start,
                end,
                curve: CurveGeometry::Line { start, end },
                parameter_range: (0., 1.),
            }
        })
        .collect();
    let region = ExactProfileRegion {
        source_name: name.into(),
        outer: ExactProfileLoop {
            source_name: format!("{name}-rim"),
            edges,
        },
        holes: vec![],
    };
    Ok(
        extrude_exact_regions(&[region], XYZ::Z * z, XYZ::X, XYZ::Y, XYZ::Z * height, 1e-6)?
            .topology,
    )
}

pub fn run(v: &Value) -> Result<Output, String> {
    let operation = match v["operation"].as_str() {
        Some("difference") => ExactBooleanOperation::Difference,
        Some("union") => ExactBooleanOperation::Union,
        Some("intersection") => ExactBooleanOperation::Intersection,
        _ => return Err("Unknown flange operation".into()),
    };
    let teeth = count(v, "teeth", 8, 24)?;
    let holes = count(v, "holes", 3, 10)?;
    let radius = number(v, "bolt_radius_m", 0.04, 0.13)? as f32;
    let height = number(v, "thickness_m", 0.15, 0.5)? as f32;
    // 齿根半径 1 m；孔心半径 0.70 m。孔内缘 ≥0.57 m，避开 0.42 m 星尖。
    let blank = prism(
        "flange",
        teeth,
        &[(0., 1.), (0.16, 1.18), (0.52, 1.18), (0.68, 1.)],
        0.,
        height,
    )?;
    let (mut tools, slot) = if v.get("slot_width_m").is_some() || v.get("slot_pitch_m").is_some() {
        let (tool, receipt) = super::flange_slot::tool(v, height)?;
        (tool.topology, Some((receipt, tool.edges)))
    } else {
        (
            prism("star", 6, &[(0., 0.42), (0.5, 0.26)], -0.12, height + 0.24)?,
            None,
        )
    };
    for i in 0..holes {
        let (sin, cos) = (TAU * i as f64 / holes as f64).sin_cos();
        let bolt = ExactPrimitiveFactory::cylinder(
            XYZ::new((0.7 * cos) as f32, (0.7 * sin) as f32, -0.08),
            XYZ::Z,
            radius,
            height + 0.16,
            ExactPrimitiveOptions::default(),
        )
        .map_err(|e| format!("Bolt {i}: {e:?}"))?;
        append_brep(&mut tools, &bolt);
    }
    let mut options = ExactAnalyticBooleanPipelineOptions::default();
    if slot.is_some() {
        // 直边和弧边分别裁剪，各占 1e-6 m 闭合预算的一半。
        options.geometric_tolerance = 5e-7;
    }
    let result = execute_brep_boolean(&blank, &tools, operation, options)
        .map_err(|e| format!("Flange: {e:?}"))?;
    let (receipt, scene) = boolean_details::describe(&result)?;
    let frames = vec![
        Frame {
            title: "齿形毛坯 / Blank".into(),
            summary: json!({"teeth":teeth}),
            scene: boolean_details::operands(&blank, [])?,
        },
        Frame {
            title: if slot.is_some() {
                "长圆槽与圆柱阵列 / Slot and bolts"
            } else {
                "星形芯与圆柱阵列 / Tools"
            }
            .into(),
            summary: json!({"solids":tools.solids.len()}),
            scene: boolean_details::operands(&tools, [])?,
        },
        Frame {
            title: "操作数叠合 / Operands".into(),
            summary: json!({"operation":v["operation"]}),
            scene: boolean_details::operands(&blank, [&tools])?,
        },
        Frame {
            title: "布尔结果 / Result".into(),
            summary: receipt.clone(),
            scene: scene.clone(),
        },
    ];
    let mut summary = json!({"demo":"boolean-flange","operation":v["operation"],"teeth":teeth,"holes":holes,"tool_solids":tools.solids.len(),"final":receipt});
    if let Some((mut slot, edges)) = slot {
        slot["face_references"] = super::flange_slot::references(&blank, &tools, &edges, &result)?;
        summary["slot"] = slot;
    }
    Ok(Output {
        scene,
        frames,
        summary,
    })
}
