//! JSON消费者中的真实原点表面命中；指数符号不应改变稳定来源顺序。
use serde_json::{Value, json};

#[test]
fn coincident_origin_hits_follow_source_order_through_json() {
    let input = json!({"aabb_near":4,"sphere_center_z":6,"sphere_radius":1,
        "triangle_z":0,"plane_z":0,"plane_normal_z":-1,"direction_scale":1,"max_targets":8});
    let result: Value =
        serde_json::from_str(&rcmg_showcase::run_example("ray-batch", &input.to_string()).unwrap())
            .unwrap();
    let hits = result["summary"]["hits"].as_array().unwrap();
    assert_eq!(
        hits.iter()
            .map(|hit| hit["target_index"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [2, 3, 0, 1]
    );
    assert_eq!(
        hits.iter()
            .map(|hit| hit["distance_m"].as_f64().unwrap())
            .collect::<Vec<_>>(),
        [0., 0., 4., 5.]
    );
    assert_eq!(hits[0]["point_m"], json!([0., 0., 0.]));
}
