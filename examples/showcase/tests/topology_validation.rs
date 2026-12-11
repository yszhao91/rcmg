//! 原作者族及JSON回写只通过公开消费者，不另实现验证算法。
use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn run(id: &str, input: &Value) -> Value {
    serde_json::from_str(&run_example(id, &input.to_string()).unwrap()).unwrap()
}
fn input(shape: &str, reverse: bool, split: bool) -> Value {
    json!({"shape":shape,"scale_m":1.,"height_m":1.,"normal_length_m":0.35,"reverse_second":reverse,"split_vertex":split,"vertices_m":null,"edges":null,"faces":null,"shell_faces":null})
}
#[test]
fn selected_predicates_keep_expected_distinctions_and_real_preview() {
    for (id, shape, reverse, split, expected) in [
        ("topo-manifold-check", "pair", true, false, true),
        ("topo-manifold-check", "pinched", true, false, false),
        ("topo-manifold-check", "pinched", true, true, true),
        ("topo-manifold-check", "hole_overuse", false, false, false),
        ("topo-manifold-check", "bad_reference", true, false, false),
        ("topo-winding-check", "pair", true, false, true),
        ("topo-winding-check", "pair", false, false, false),
        ("topo-winding-check", "hole_pair", true, false, true),
    ] {
        let s = run(id, &input(shape, reverse, split));
        assert_eq!(s["summary"]["accepted"], expected, "{id}/{shape}");
        assert_eq!(s["summary"]["error"].is_null(), expected);
        assert!(!s["scene"]["lines"].as_array().unwrap().is_empty());
        if shape != "bad_reference" {
            assert_eq!(s["summary"]["preview_rejections"], json!([]));
        }
    }
}
#[test]
fn provided_winding_and_identity_change_without_rebuilding_author_coordinates() {
    let a = run("topo-winding-check", &input("pair", false, false));
    let b = run("topo-winding-check", &input("pair", true, false));
    assert_eq!(
        a["summary"]["source"]["vertices_m"],
        b["summary"]["source"]["vertices_m"]
    );
    assert_eq!(
        a["summary"]["source"]["edges"],
        b["summary"]["source"]["edges"]
    );
    let mut ring = a["summary"]["source"]["faces"][1]["outer"]
        .as_array()
        .unwrap()
        .clone();
    ring.reverse();
    assert_eq!(b["summary"]["source"]["faces"][1]["outer"], json!(ring));
    let s = run("topo-manifold-check", &input("pinched", true, true));
    assert_eq!(
        s["summary"]["source"]["vertices_m"][0],
        s["summary"]["source"]["vertices_m"][5]
    );
    assert!(
        s["scene"]["labels"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["text"] == "V0 / V5")
    );
}
#[test]
fn source_json_roundtrip_and_bad_reference_recovery_are_real() {
    let mut v = input("pair", true, false);
    let source = run("topo-winding-check", &v);
    for field in ["vertices_m", "edges", "faces"] {
        v[field] = source["summary"]["source"][field].clone();
    }
    v["shell_faces"] = source["summary"]["shell_faces"].clone();
    assert_eq!(run("topo-winding-check", &v)["summary"]["accepted"], true);
    v["faces"][0]["outer"][2] = json!(999);
    assert_eq!(
        run("topo-manifold-check", &v)["summary"]["error"],
        "InvalidReference"
    );
    v["faces"][0]["outer"][2] = source["summary"]["source"]["faces"][0]["outer"][2].clone();
    assert_eq!(run("topo-manifold-check", &v)["summary"]["accepted"], true);
    v["edges"][0]["start"] = json!(1u64 << 40);
    assert!(
        run_example("topo-manifold-check", &v.to_string())
            .unwrap_err()
            .contains("32-bit")
    );
}

#[test]
fn hole_author_winding_is_opposite_outer_material_boundary() {
    let data = run("topo-winding-check", &input("hole_pair", true, false));
    let source = &data["summary"]["source"];
    let points = |ring: &Value| {
        ring.as_array()
            .unwrap()
            .iter()
            .map(|edge| {
                let id = source["edges"][edge.as_u64().unwrap() as usize]["start"]
                    .as_u64()
                    .unwrap() as usize;
                core::array::from_fn(|axis| source["vertices_m"][id][axis].as_f64().unwrap())
            })
            .collect::<Vec<[f64; 3]>>()
    };
    let face = &source["faces"][0];
    assert!(rcmg_mesh::polygon_unit_normal(&points(&face["outer"])).unwrap()[2] > 0.);
    assert!(rcmg_mesh::polygon_unit_normal(&points(&face["holes"][0])).unwrap()[2] < 0.);
}
