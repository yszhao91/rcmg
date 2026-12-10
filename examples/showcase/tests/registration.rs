//! 使用目录中的真实预设，核对每个独立入口和实际前后显示数据。
use serde_json::Value;
#[test]
fn separate_registration_and_odometry_examples_keep_real_status_and_geometry() {
    let catalog: Value =
        serde_json::from_str(include_str!("../../../docs/examples/catalog.json")).unwrap();
    let mut counts = [0; 3];
    for e in catalog["examples"].as_array().unwrap() {
        let Some(id) = e["entry_selector"].as_str() else {
            continue;
        };
        let index = match id {
            "registration-icp" => 0,
            "registration-ndt" => 1,
            "odometry-rigid" => 2,
            _ => continue,
        };
        for (name, input) in e["runtime"]["presets"].as_object().unwrap() {
            let out: Value =
                serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap())
                    .unwrap();
            let s = &out["summary"];
            counts[index] += 1;
            if index == 2 {
                assert_eq!(
                    s["positions_m"].as_array().unwrap().len(),
                    input["steps"].as_u64().unwrap() as usize + 1
                );
                if name.contains("Square") {
                    assert!(
                        s["positions_m"][4].as_array().unwrap().iter().all(|x| x
                            .as_f64()
                            .unwrap()
                            .abs()
                            < 1e-12)
                    );
                }
                continue;
            }
            assert!(
                out["scene"]["lines"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|l| l["points_only"] == true)
            );
            if name.contains("overlap") || name.contains("Sparse") {
                assert_eq!(s["status"], "rejected");
                assert_eq!(out["frames"].as_array().unwrap().len(), 1);
            } else {
                assert_eq!(s["status"], "candidate");
                assert_eq!(out["frames"].as_array().unwrap().len(), 2);
                if name.contains("motion") || name.contains("scale") {
                    assert!(s["known_pair_rms_m"].as_f64().unwrap() < 1e-5);
                }
                if name.contains("One") {
                    assert_eq!(s["iterations"], 1);
                    assert_eq!(
                        s["termination"],
                        if index == 0 {
                            "IterationLimit"
                        } else {
                            "MaxIterations"
                        }
                    );
                }
            }
        }
    }
    assert_eq!(counts, [5, 7, 3]);
}
