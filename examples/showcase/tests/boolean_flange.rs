//! 用独立解析截面积核验齿形毛坯与多个互不相交的贯穿刀具体积。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
use std::f64::consts::PI;

#[test]
fn compound_tools_preserve_material_and_sources() {
    for (teeth, holes, r, h) in [(16, 6, 0.1, 0.32), (8, 3, 0.04, 0.15), (24, 10, 0.13, 0.5)] {
        let step = 2. * PI / teeth as f64;
        let area = 0.5
            * teeth as f64
            * (2. * 1.18 * (0.16 * step).sin()
                + 1.18 * 1.18 * (0.36 * step).sin()
                + (0.32 * step).sin());
        let bolts = holes as f64 * PI * r * r;
        let star = 3. * 0.42 * 0.26;
        for (op, volume, solids, cylinders) in [
            ("difference", (area - star - bolts) * h, 1, holes),
            ("intersection", (star + bolts) * h, holes + 1, holes),
            ("union", area * h + star * 0.24 + bolts * 0.16, 1, holes * 2),
        ] {
            let input = json!({"operation":op,"teeth":teeth,"holes":holes,"bolt_radius_m":r,"thickness_m":h});
            let out: Value =
                serde_json::from_str(&run_example("boolean-flange", &input.to_string()).unwrap())
                    .unwrap();
            let result = &out["summary"]["final"];
            assert_eq!(result["solids"], solids);
            assert_eq!(result["shells"], solids);
            assert_eq!(result["cylindrical_faces"], cylinders);
            assert_eq!(result["audit_present"], true);
            assert_eq!(out["frames"][3]["scene"], out["scene"]);
            let sources = result["face_sources"].as_array().unwrap();
            assert_eq!(sources.len() as u64, result["faces"].as_u64().unwrap());
            assert!(sources.iter().all(|s| !s.as_array().unwrap().is_empty()));
            // 有界弦差积分误差预算 0.0002 m³，覆盖 10 个圆柱的离散边界。
            assert!(
                (result["volume_m3"].as_f64().unwrap() - volume).abs() < 2e-4,
                "{input} {} vs {volume}",
                result["volume_m3"]
            );
        }
    }
}

#[test]
fn invalid_flange_inputs_are_rejected() {
    for (field, bad) in [
        ("teeth", json!(7)),
        ("holes", json!(11)),
        ("bolt_radius_m", json!(0.2)),
        ("thickness_m", json!(0)),
        ("operation", json!("xor")),
    ] {
        let mut input = json!({"operation":"difference","teeth":16,"holes":6,"bolt_radius_m":0.1,"thickness_m":0.32});
        input[field] = bad;
        assert!(run_example("boolean-flange", &input.to_string()).is_err());
    }
}

#[test]
fn driven_slot_rebuilds_with_analytic_volume_and_closed_shells() {
    let step = PI / 8.;
    let blank = 8.
        * (2. * 1.18 * (0.16 * step).sin()
            + 1.18 * 1.18 * (0.36 * step).sin()
            + (0.32 * step).sin());
    let bolts = 6. * PI * 0.1 * 0.1;
    for (width, pitch) in [(0.12, 0.24), (0.28, 0.54), (0.38, 0.64)] {
        let slot = width * pitch + PI * width * width / 4.;
        for (op, volume, solids) in [
            ("difference", (blank - slot - bolts) * 0.32, 1),
            ("intersection", (slot + bolts) * 0.32, 7),
            ("union", blank * 0.32 + slot * 0.24 + bolts * 0.16, 1),
        ] {
            let v = json!({"operation":op,"teeth":16,"holes":6,"bolt_radius_m":0.1,"thickness_m":0.32,
                "slot_width_m":width,"slot_pitch_m":pitch});
            let raw = run_example("boolean-flange", &v.to_string())
                .unwrap_or_else(|error| panic!("{v} {error}"));
            let output: Value = serde_json::from_str(&raw).unwrap();
            let slot = &output["summary"]["slot"];
            assert_eq!(slot["remaining_dof"], 0);
            assert!((slot["length_m"].as_f64().unwrap() - width - pitch).abs() < 2e-6);
            let result = &output["summary"]["final"];
            assert_eq!(result["solids"], solids);
            assert_eq!(result["shells"], solids);
            assert_eq!(result["audit_present"], true);
            let references = slot["face_references"].as_object().unwrap();
            assert_eq!(references.len(), 6);
            for edge in slot["edges"].as_array().unwrap() {
                let r = &references[&format!("slot/{}", edge.as_str().unwrap())];
                let faces = r["result_faces"].as_array().unwrap();
                assert!(!faces.is_empty(), "{op} {edge}: {r}");
                assert_eq!(
                    r["status"],
                    if faces.len() == 1 { "unique" } else { "split" }
                );
                for face in faces {
                    let inputs = result["face_sources"][face.as_u64().unwrap() as usize]
                        .as_array()
                        .unwrap();
                    assert!(
                        inputs
                            .iter()
                            .any(|s| s["operand"] == "Tool" && s["face"] == r["tool_face"])
                    );
                }
            }
            assert!(
                result["face_sources"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|s| !s.as_array().unwrap().is_empty())
            );
            assert!(
                (result["volume_m3"].as_f64().unwrap() - volume).abs() < 2e-4,
                "{v}: {} vs {volume}",
                result["volume_m3"]
            );
        }
    }
}

#[test]
fn partial_or_oversize_slot_must_not_silently_produce_a_star() {
    for bad in [
        json!({"slot_width_m":0.2}),
        json!({"slot_pitch_m":0.6}),
        json!({"slot_pitch_m":0.6,"slot_width_m":0.45}),
    ] {
        let mut v = json!({"operation":"difference","teeth":16,"holes":6,"bolt_radius_m":0.1,"thickness_m":0.32});
        v.as_object_mut()
            .unwrap()
            .extend(bad.as_object().unwrap().clone());
        assert!(run_example("boolean-flange", &v.to_string()).is_err());
    }
}
