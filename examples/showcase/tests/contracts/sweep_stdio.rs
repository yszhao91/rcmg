//! 核对大模型可搜索、可复现的折角样式与回退结果。
use super::Client;
use serde_json::json;

#[test]
fn sweep_joins_through_stdio() {
    let mut c = Client::new();
    let id = "cad-sweep";
    let search = c.call("rcmg_search", json!({"query":"双孔管廊"}));
    assert!(
        search["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["id"] == id)
    );
    let info = c.call("rcmg_describe", json!({"id":id}));
    assert_eq!(
        info["parameters"]["join"]["enum"].as_array().unwrap().len(),
        4
    );
    for style in ["round", "square", "bevel", "miter", "miter-limit"] {
        let v = c.call("rcmg_run", json!({"id":id,"preset":style}));
        let summary = &v["summary"];
        assert_eq!(
            summary["applied_join"],
            if style == "miter-limit" {
                "square"
            } else {
                style
            }
        );
        assert_eq!(summary["holes"], 2);
        assert!(v["geometry"]["paths"].as_u64().unwrap() > 0);
    }
    let v = c.call(
        "rcmg_run",
        json!({"id":id,"parameters":{"turn_deg":0,"wall_m":0.5}}),
    );
    assert_eq!(v["summary"]["applied_join"], "straight");
    assert!((v["summary"]["volume_m3"].as_f64().unwrap() - 144.).abs() < 1e-10);
    c.finish();
}

#[test]
fn spatial_sweep_through_stdio() {
    let mut c = Client::new();
    let id = "cad-space-sweep";
    let info = c.call("rcmg_describe", json!({"id":id}));
    assert_eq!(
        info["parameters"]["mode"]["enum"].as_array().unwrap().len(),
        6
    );
    for style in ["round", "fillet", "mixed", "square", "bevel", "miter"] {
        let v = c.call("rcmg_run", json!({"id":id,"preset":style}));
        let summary = &v["summary"];
        assert_eq!(summary["mode"], style);
        assert_eq!(summary["holes"], 2);
        assert_eq!(summary["solids"], 1);
        let curved = matches!(style, "round" | "fillet" | "mixed");
        assert_eq!(summary["revolved_faces"].as_u64().unwrap() > 0, curved);
        assert_eq!(summary["arc_rails"].as_u64().unwrap() > 0, curved);
        assert!(v["geometry"]["paths"].as_u64().unwrap() > 0);
    }
    let q = c.call(
        "rcmg_run",
        json!({"id":id,"parameters":{
            "path_m":[[0,0,12],[0,0,0],[-12,0,0]],"profile_x":[-1,0,0],
            "corners":[{"fillet":{"radius_m":12}}]
        }}),
    );
    assert_eq!(q["summary"]["faces"], 14);
    assert_eq!(q["summary"]["revolved_faces"], 12);
    assert!(
        (q["summary"]["volume_m3"].as_f64().unwrap() - 54. * std::f64::consts::PI).abs() < 0.03
    );
    c.finish();
}
