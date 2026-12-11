use rcmg_showcase::run_example;
use serde_json::{Value, json};
fn run(id: &str, v: Value) -> Value {
    serde_json::from_str(&run_example(id, &v.to_string()).unwrap()).unwrap()
}
#[test]
fn actual_surface_consumer_preserves_author_points_and_weighted_centroid() {
    let v = json!({"vertices_m":[[0,0,0],[6,0,0],[0,2,0]],"triangles":[[0,1,2]],"max_vertices":512,"max_work":100000,"cancel_after":100000});
    let s = run("mesh-surface-properties", v.clone());
    assert_eq!(s["summary"]["properties"]["area_m2"], 6.);
    assert_eq!(s["summary"]["properties"]["surface_centroid_m"][0], 2.);
    for (actual, author) in s["summary"]["source_vertices_m"]
        .as_array()
        .unwrap()
        .iter()
        .zip(v["vertices_m"].as_array().unwrap())
    {
        for axis in 0..3 {
            assert_eq!(
                actual[axis].as_f64().unwrap().to_bits(),
                author[axis].as_f64().unwrap().to_bits()
            );
        }
    }
    let mut bad = v;
    bad["triangles"] = json!([[0, 1, 99]]);
    let s = run("mesh-surface-properties", bad);
    assert_eq!(s["summary"]["properties"], Value::Null);
    assert_eq!(s["summary"]["status"], "rejected");
    assert!(
        s["summary"]["error_reason"]
            .as_str()
            .unwrap()
            .contains("InvalidTriangle")
    );
}
#[test]
fn actual_volume_consumer_exposes_full_tensor_and_rejects_open_input() {
    let mut v = json!({"shape":"cube","width_m":1,"height_m":1,"depth_m":1,"shift_m":0,"cut_ratio":0.5,"cavity_offset":0.3,"max_vertices":512,"max_work":100000,"cancel_after":100000});
    let s = run("mesh-mass-properties", v.clone());
    assert_eq!(s["summary"]["properties"]["volume_m3"], 1.);
    assert!(
        (s["summary"]["properties"]["inertia_centroid_m5"][0][0]
            .as_f64()
            .unwrap()
            - 1. / 6.)
            .abs()
            < 1e-14
    );
    v["shape"] = json!("open");
    let s = run("mesh-mass-properties", v);
    assert_eq!(s["summary"]["properties"], Value::Null);
    assert_eq!(s["summary"]["error_reason"], "InvalidClosedBoundary");
}

#[test]
fn invalid_cavity_input_does_not_panic_in_cutaway_preview() {
    let v = json!({"shape":"cavity","width_m":0.01,"height_m":1,"depth_m":1,"shift_m":0,"max_vertices":512,"max_work":100000,"cancel_after":100000});
    let s = run("mesh-mass-properties", v);
    assert_eq!(s["summary"]["properties"], Value::Null);
    assert_eq!(s["summary"]["status"], "rejected");
    assert_eq!(s["summary"]["display_cutaway"], false);
}
