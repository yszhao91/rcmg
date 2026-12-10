use serde_json::json;
#[test]
fn distinct_gjk_examples_show_contact_separation_and_explicit_unresolved() {
    for id in ["gjk-spheres", "gjk-boxes"] {
        for (x, budget, status) in [
            (0., 64, "within_tolerance"),
            (2., 64, "within_tolerance"),
            (4., 64, "separated"),
            (0., 0, "unresolved"),
            (0.5, 1, "unresolved"),
        ] {
            let input = json!({"offset_x_m":x,"offset_y_m":0.,"offset_z_m":0.,"size_m":1.,"tolerance_m":1e-7,"maximum_iterations":budget,"thickness_ratio":1.});
            let output: serde_json::Value =
                serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap())
                    .unwrap();
            assert_eq!(output["summary"]["status"], status, "{id} {x} {budget}");
            assert_eq!(output["scene"]["dimension"], 3);
        }
    }
}
