//! 真实圆柱开孔：一张周期内壁、两条圆周边界；参数缝保留诊断身份但不是实体棱线。
use rcmg_showcase::run_example;
use serde_json::{Value, json};

#[test]
fn cylinder_cut_classifies_one_periodic_wall_seam_without_deleting_topology() {
    let input = json!({"scale":1.,"radius":0.3,"operation":"difference"});
    let value: Value =
        serde_json::from_str(&run_example("boolean-exact-cylinder", &input.to_string()).unwrap())
            .unwrap();
    let step = &value["summary"]["steps"][0];
    assert_eq!(step["faces"], 7);
    assert_eq!(step["cylindrical_faces"], 1);
    assert_eq!(step["periodic_parameter_seams"], 1);
    let edges = value["scene"]["lines"].as_array().unwrap();
    assert_eq!(edges.len(), step["edges"].as_u64().unwrap() as usize);
    let seams: Vec<_> = edges
        .iter()
        .filter(|line| line["parameter_seam"] == true)
        .collect();
    assert_eq!(seams.len(), 1);
    let points = seams[0]["points"].as_array().unwrap();
    assert_eq!(points.len(), 2);
    assert_eq!(points[0][0], points[1][0]);
    assert_eq!(points[0][1], points[1][1]);
    assert_ne!(points[0][2], points[1][2]);
    let circular = edges
        .iter()
        .filter(|line| {
            line["parameter_seam"] != true && line["points"].as_array().unwrap().len() > 2
        })
        .count();
    assert_eq!(circular, 2, "上下孔口的真实圆周必须保留");
}
