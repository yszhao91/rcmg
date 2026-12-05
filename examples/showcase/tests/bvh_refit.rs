//! 案例按原AABB/BVH展示真实refit与稳定序号，不依赖绘图重算。
use serde_json::json;
#[test]
fn bvh_refit_updates_the_primitive_table_and_preserves_input_ids() {
    let value = json!({"boxes":[[0,0,0,1,1,1],[9,0,0,10,1,1]],"query":[0,0,0,2,2,2],"refit_first":true,"move_first":[20,0,0,21,1,1]});
    let result: serde_json::Value = serde_json::from_str(
        &rcmg_showcase::run_example("spatial-lbvh", &value.to_string()).unwrap(),
    )
    .unwrap();
    assert_eq!(result["summary"]["initial_overlap"], json!([0]));
    assert_eq!(result["summary"]["after_move"], json!([]));
    assert_eq!(result["frames"].as_array().unwrap().len(), 2);
}
