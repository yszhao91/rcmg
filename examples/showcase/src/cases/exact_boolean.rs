//! 精确B-Rep布尔真实消费者；显示网格只是原精确结果的派生物。
use super::modeling::snapshot::brep_feature_scene as brep_scene;
use crate::model::{Frame, Output, count, number};
use rcmg_cad::api::{analysis::measurement::*, kernel::boolean::*, modeling::primitives::*};
use rcmg_core::{Mat3, XYZ};
use rcmg_topo::BRepTopology;
use serde_json::{Value, json};

pub fn run(kind: &str, v: &Value) -> Result<Output, String> {
    let s = number(v, "scale", 0.5, 2.)? as f32;
    let op = match v["operation"].as_str() {
        Some("union") => ExactBooleanOperation::Union,
        Some("intersection") => ExactBooleanOperation::Intersection,
        Some("difference") => ExactBooleanOperation::Difference,
        _ => return Err("Unknown exact Boolean operation".into()),
    };
    let a = cuboid([0.; 3], [2. * s, 2. * s, s], 0.)?;
    let tools = match kind {
        "relations" => {
            let (origin, size) = match v["relation"].as_str() {
                Some("overlap") => ([s, s, 0.], [2. * s, 2. * s, s]),
                Some("disjoint") => ([3. * s, 0., 0.], [s, s, s]),
                Some("contained") => ([0.5 * s, 0.5 * s, 0.25 * s], [s, s, 0.5 * s]),
                Some("equal") => ([0.; 3], [2. * s, 2. * s, s]),
                Some("touching") => ([2. * s, 0., 0.], [s, 2. * s, s]),
                _ => return Err("Unknown exact solid relation".into()),
            };
            vec![cuboid(origin, size, 0.)?]
        }
        "rotated" => vec![cuboid(
            [s, -0.25 * s, 0.25 * s],
            [1.5 * s, 1.5 * s, s],
            number(v, "angle", 0.15, 1.)? as f32,
        )?],
        "cutters" => {
            let n = count(v, "cutters", 1, 3)?;
            (0..n)
                .map(|i| {
                    cuboid(
                        [(0.25 + i as f32 * 0.5) * s, -0.25 * s, -0.25 * s],
                        [0.2 * s, 2.5 * s, 1.5 * s],
                        0.,
                    )
                })
                .collect::<Result<Vec<_>, _>>()?
        }
        "cavity" => vec![cuboid([0.5 * s, 0.5 * s, 0.25 * s], [s, s, 0.5 * s], 0.)?],
        "cylinder" => vec![
            ExactPrimitiveFactory::cylinder(
                XYZ::new(s, s, -0.5 * s),
                XYZ::new(0., 0., 1.),
                number(v, "radius", 0.15, 0.6)? as f32 * s,
                2. * s,
                ExactPrimitiveOptions::default(),
            )
            .map_err(|e| format!("Cylinder operand: {e:?}"))?,
        ],
        _ => return Err("Unknown exact Boolean scenario".into()),
    };
    let mut input_scene = brep_scene(&a)?;
    for b in &tools {
        let scene = brep_scene(b)?;
        input_scene.lines.extend(scene.lines);
        input_scene.triangles.extend(scene.triangles);
    }
    let mut frames = vec![Frame {
        title: "操作数 / Operands".into(),
        summary: json!({"target_solids":a.solids.len(),"tools":tools.len()}),
        scene: input_scene,
    }];
    let mut current = a;
    let mut receipts = vec![];
    for (i, b) in tools.iter().enumerate() {
        let result = execute_brep_boolean(
            &current,
            b,
            op,
            ExactAnalyticBooleanPipelineOptions::default(),
        )
        .map_err(|e| format!("Exact Boolean step {}: {e:?}", i + 1))?;
        let volume = if result.topology.solids.is_empty() {
            0.
        } else {
            compute_exact_mass_properties(&result.topology, ExactMassPropertiesOptions::default())
                .map_err(|e| format!("Boolean mass: {e:?}"))?
                .volume
        };
        let receipt = json!({"strategy":format!("{:?}",result.strategy),"solids":result.topology.solids.len(),"shells":result.topology.shells.len(),"faces":result.topology.faces.len(),"edges":result.topology.edges.len(),"volume_m3":volume,"audit_present":result.audit.is_some(),"face_sources":result.face_sources.iter().map(|sources|sources.iter().map(|s|json!({"operand":format!("{:?}",s.operand),"face":s.face.0})).collect::<Vec<_>>()).collect::<Vec<_>>()});
        let scene = brep_scene(&result.topology)?;
        let mut receipt = receipt;
        receipt["cylindrical_faces"] = json!(
            result
                .topology
                .faces
                .iter()
                .filter(|face| matches!(face.surface, rcmg_topo::SurfaceGeometry::Cylinder(_)))
                .count()
        );
        receipt["periodic_parameter_seams"] = json!(
            scene
                .lines
                .iter()
                .filter(|line| line.parameter_seam)
                .count()
        );
        frames.push(Frame {
            title: format!("布尔步骤 {} / Boolean step {}", i + 1, i + 1),
            summary: receipt.clone(),
            scene,
        });
        receipts.push(receipt);
        current = result.topology;
    }
    let scene = frames.last().ok_or("Missing Boolean result")?.scene.clone();
    Ok(Output {
        summary: json!({"operation":v["operation"],"scenario":kind,"steps":receipts,"length_unit":"m","scope":"Original exact B-Rep dispatcher and audit; tessellation is display only. Face sources are per-step operand indices, not persistent App document identities."}),
        scene,
        frames,
    })
}
pub(super) fn cuboid(origin: [f32; 3], size: [f32; 3], angle: f32) -> Result<BRepTopology, String> {
    let rotation = Mat3::from_rotation_z(angle);
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(origin[0], origin[1], origin[2]),
        rotation * XYZ::new(1., 0., 0.),
        rotation * XYZ::new(0., 1., 0.),
    )
    .map_err(|e| format!("Primitive frame: {e:?}"))?;
    ExactPrimitiveFactory::cuboid(frame, size, ExactPrimitiveOptions::default())
        .map_err(|e| format!("Cuboid operand: {e:?}"))
}
