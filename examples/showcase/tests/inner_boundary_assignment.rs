//! 通过真正JSON入口对照矩形归属oracle；原生与WASM共用同一消费者。
use serde_json::{Value, json};

fn input(separator: [f32; 4]) -> Value {
    json!({"point_uv":[0.35,0.5],"separator_uv":separator,"world_scale_m":1.,"skew":0.,"mirror_u":false})
}
fn run(input: &Value) -> Result<Value, String> {
    rcmg_showcase::run_example("inner-boundary-assignment", &input.to_string())
        .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
}

#[test]
fn native_ids_material_area_and_point_receipts_survive_world_frames() {
    for (separator, expected) in [
        ([0.1, 0.1, 1.2, 0.9], vec![1, 2]),
        ([0.75, 0.2, 1.2, 0.8], vec![1]),
    ] {
        for (scale, skew, mirror) in [
            (1., 0., false),
            (3., 0.6, true),
            (2e-8, -0.4, false),
            (2e20, 0.5, true),
        ] {
            let mut value = input(separator);
            value["world_scale_m"] = json!(scale);
            value["skew"] = json!(skew);
            value["mirror_u"] = json!(mirror);
            let output = run(&value).unwrap();
            let summary = &output["summary"];
            assert_eq!(summary["captured_loop_ids"], json!(expected));
            assert_eq!(summary["raw_inner_boundary_count"], 2);
            assert_eq!(summary["material_hole_count"], 1);
            assert_eq!(summary["source_unchanged"], true);
            assert_eq!(
                summary["boundaries"][0],
                json!({"loop_id":1,"kind":"material"})
            );
            let point = &summary["boundaries"][1];
            assert_eq!(point["loop_id"], 2);
            assert_eq!(point["vertex_id"], 8);
            assert_eq!(point["kind"], "declared_point");
            for (i, expected) in [0.35, 0.5].into_iter().enumerate() {
                assert!((point["parameter_point"][i].as_f64().unwrap() - expected).abs() < 1e-6);
            }
        }
    }
}

#[test]
fn ambiguous_boundary_invalid_frame_and_unknown_fields_are_rejected() {
    assert!(
        run(&input([0.35, 0.1, 1.2, 0.9]))
            .unwrap_err()
            .contains("归属不唯一")
    );
    for scale in [0., -1.] {
        let mut value = input([0.1, 0.1, 1.2, 0.9]);
        value["world_scale_m"] = json!(scale);
        assert!(run(&value).is_err());
    }
    let mut value = input([0.1, 0.1, 1.2, 0.9]);
    value["unexpected"] = json!(1);
    assert!(run(&value).is_err());
    let mut value = input([0.1, 0.1, 1.2, 0.9]);
    value["point_uv"] = json!([0.9, 0.5]);
    assert!(run(&value).unwrap_err().contains("原面材料内部"));
}
