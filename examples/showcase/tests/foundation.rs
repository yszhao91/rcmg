//! 基础结构的已知离散结果与独立数值合同，不以运行成功冒充正确性。
use serde_json::{Value, json};
fn run(id: &str, v: Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &v.to_string()).unwrap()).unwrap()
}
#[test]
fn union_and_rollback_restore_known_components() {
    let r = run(
        "disjoint-set",
        json!({"nodes":6,"edges":[[0,1],[0,1],[1,2],[3,4]]}),
    );
    assert_eq!(r["summary"]["components"], 3);
    assert_eq!(r["scene"]["labels"].as_array().unwrap().len(), 6);
    assert_eq!(
        r["summary"]["successful_unions"],
        json!([true, false, true, true])
    );
    let r = run(
        "rollback-set",
        json!({"nodes":6,"edges":[[0,1],[1,2],[3,4],[2,4]],"checkpoint_after":1}),
    );
    assert_eq!(r["summary"]["before_rollback"], 2);
    assert_eq!(r["summary"]["after_rollback"], 5);
    assert_eq!(r["summary"]["roots"], json!([0, 0, 2, 3, 4, 5]));
}
#[test]
fn dependency_cycle_does_not_mark_downstream_as_cyclic() {
    let r = run(
        "dependency-graph",
        json!({"nodes":5,"edges":[[0,1],[1,2],[2,1],[2,3]]}),
    );
    assert_eq!(r["summary"]["cyclic_components"], json!([[1, 2]]));
    assert_eq!(r["summary"]["executable_prefix"], json!([0, 4]));
    assert!(r["summary"]["complete_order"].is_null());
    assert_eq!(r["summary"]["acyclic"], false);
}
#[test]
fn reused_arena_slot_does_not_revive_old_identity() {
    let r = run(
        "stable-arena",
        json!({"values":[1,2,3,4],"remove":1,"replacement":7}),
    );
    assert_eq!(r["summary"]["old_handle"], json!([1, 1]));
    assert_eq!(r["summary"]["new_handle"], json!([1, 2]));
    assert_eq!(r["summary"]["old_handle_valid"], false);
    assert_eq!(r["summary"]["replacement"], 7.);
    assert_eq!(r["summary"]["slots"], 4);
}
#[test]
fn schedule_respects_half_open_endpoints_and_rolls_back_state() {
    let r = run(
        "segment-schedule",
        json!({"domain":4,"intervals":[[0,2,7],[1,4,9]]}),
    );
    let states = r["summary"]["states"].as_array().unwrap();
    assert_eq!(states[0], json!([7]));
    let mut overlap = states[1]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap())
        .collect::<Vec<_>>();
    overlap.sort();
    assert_eq!(overlap, vec![7, 9]);
    assert_eq!(states[2], json!([9]));
    assert_eq!(states[3], json!([9]));
    assert_eq!(r["summary"]["state_after_traversal"], json!([]));
}
#[test]
fn dynamic_connectivity_observes_removal_time() {
    let r = run(
        "dynamic-connectivity",
        json!({"nodes":3,"operations":[["add",0,1],["add",1,2],["query",0,2],["remove",1,2],["query",0,2]]}),
    );
    assert_eq!(
        r["summary"]["answers"],
        json!([{"operation_index":2,"connected":true},{"operation_index":4,"connected":false}])
    );
}
#[test]
fn sparse_duplicate_reduction_and_matvec_match_known_values() {
    let r = run(
        "sparse-storage",
        json!({"size":3,"entries":[[0,0,1],[0,0,2],[1,2,4],[2,1,-1]],"vector":[1,2,3]}),
    );
    assert_eq!(r["summary"]["nnz"], 3);
    assert_eq!(r["summary"]["product"], json!([3., 12., -2.]));
    assert_eq!(r["summary"]["row_offsets"], json!([0, 1, 2, 3]));
}
#[test]
fn interval_bounds_enclose_known_extremes_and_reject_zero_divisor() {
    let r = run("interval-arithmetic", json!({"bounds":[1,2,3,4]}));
    assert!(r["summary"]["sum"][0].as_f64().unwrap() <= 4.);
    assert!(r["summary"]["sum"][1].as_f64().unwrap() >= 6.);
    assert!(r["summary"]["product"][0].as_f64().unwrap() <= 3.);
    assert!(r["summary"]["product"][1].as_f64().unwrap() >= 8.);
    let r = run("interval-arithmetic", json!({"bounds":[-2,3,-1,1]}));
    assert_eq!(r["summary"]["division_error"], "DivisionByZeroInterval");
    assert!(r["summary"]["quotient"].is_null());
    assert_eq!(r["summary"]["intersection"], json!([-1., 1.]));
}
