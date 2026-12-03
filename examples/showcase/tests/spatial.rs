//! 解析可知的独立结果；不以不同索引互相一致代替正确性。
use serde_json::{Value, json};
fn run(id: &str, v: Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &v.to_string()).unwrap()).unwrap()
}
fn boxes() -> Value {
    json!({"boxes":[[0,0,0,2,2,2],[3,0,0,4,1,1],[1,1,1,3,3,3],[6,6,6,7,7,7]],
        "query":[1.5,0.5,0.5,2.5,2.5,2.5],"move_first":[8,8,8,9,9,9]})
}
#[test]
fn exact_neighbours_distinguish_distance_and_squared_distance() {
    let v =
        json!({"points":[[0,0,0],[2,0,0],[5,0,0],[0,3,0]],"target":[1.75,0,0],"radius":1,"k":2});
    let kd = run("spatial-kd", v.clone());
    let vp = run("spatial-vp", v);
    for r in [&kd, &vp] {
        assert_eq!(r["summary"]["nearest"]["id"], 1);
        assert_eq!(r["summary"]["within_radius"], json!([1]));
        assert_eq!(r["summary"]["k_nearest"][1]["id"], 0);
    }
    assert_eq!(kd["summary"]["nearest"]["distance_squared"], 0.0625);
    assert_eq!(vp["summary"]["nearest"]["distance"], 0.25);
    assert_eq!(kd["summary"]["after_insert_and_rebalance"]["id"], 4);
}
#[test]
fn static_and_mutating_bounds_have_known_overlap_ids() {
    for id in [
        "spatial-packed",
        "spatial-lbvh",
        "spatial-dynamic",
        "spatial-rstar",
        "spatial-octree",
        "spatial-grid",
    ] {
        let r = run(id, boxes());
        assert_eq!(r["summary"]["initial_overlap"], json!([0, 2]), "{id}");
        if id == "spatial-lbvh" {
            assert_eq!(r["summary"]["raw_leaf_candidates"], json!([0, 1, 2, 3]));
        }
        if !["spatial-packed", "spatial-lbvh"].contains(&id) {
            assert_eq!(r["summary"]["after_move"], json!([2]), "{id}");
            assert_eq!(r["summary"]["after_remove_last"], json!([2]), "{id}");
            let mut v = boxes();
            v["query"] = json!([6, 6, 6, 9, 9, 9]);
            let r = run(id, v);
            assert_eq!(r["summary"]["initial_overlap"], json!([3]));
            assert_eq!(r["summary"]["after_move"], json!([0, 3]));
            assert_eq!(r["summary"]["after_remove_last"], json!([0]));
        }
    }
}
#[test]
fn sweep_pairs_include_touching_boxes_and_update_original_ids() {
    let r = run("spatial-sweep", boxes());
    assert_eq!(r["summary"]["initial_pairs"], json!([[0, 2], [1, 2]]));
    assert_eq!(r["summary"]["after_move"], json!([[1, 2]]));
}
#[test]
fn morton_codes_roundtrip_without_javascript_integer_truncation() {
    let r = run(
        "spatial-morton",
        json!({"points":[[0,0,0],[1,0,0],[0,1,0],[0,0,1]],"bounds":[0,0,0,1,1,1],"depth":1}),
    );
    let codes: Vec<_> = r["summary"]["order"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["code_u64"].clone())
        .collect();
    assert_eq!(
        codes,
        json!(["0", "1", "2", "4"]).as_array().unwrap().clone()
    );
    let r = run(
        "spatial-morton",
        json!({"points":[[1,1,1]],"bounds":[0,0,0,1,1,1],"depth":21}),
    );
    assert_eq!(r["summary"]["order"][0]["code_u64"], "9223372036854775807");
}
#[test]
fn interval_queries_preserve_closed_shared_endpoints() {
    let r = run(
        "spatial-interval",
        json!({"intervals":[[0,2],[2,4],[5,6]],"parameter":2,"query":[2,5]}),
    );
    assert_eq!(r["summary"]["point_hits"], json!([0, 1]));
    assert_eq!(r["summary"]["overlap_hits"], json!([0, 1, 2]));
}
#[test]
fn calendar_reschedule_changes_tie_order_and_cancellation_removes_event() {
    let r = run(
        "spatial-events",
        json!({"events":[[2,20],[1,10],[1,11],[4,40]],"reschedule_id":0,"new_time":1,"cancel_id":2,"cutoff":1}),
    );
    assert_eq!(r["summary"]["due"][0]["id"], 1);
    assert_eq!(r["summary"]["due"][1]["id"], 0);
    assert_eq!(r["summary"]["remaining"], 1);
    assert_eq!(r["summary"]["next"]["id"], 3);
}
