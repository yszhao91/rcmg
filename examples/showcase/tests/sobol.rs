use rcmg_showcase::run_example;
use serde_json::{Value, json};
#[test]
fn real_consumer_preserves_origin_net_and_shift_and_rejects_invalid_input() {
    for shift in [0, 123456789, u32::MAX] {
        let input = json!({"count":256,"shift_x":shift,"shift_y":shift});
        let v: Value =
            serde_json::from_str(&run_example("sobol-2d", &input.to_string()).unwrap()).unwrap();
        assert!(
            v["summary"]["cells_4x4"]
                .as_array()
                .unwrap()
                .iter()
                .all(|c| c == 16)
        );
        assert_eq!(v["scene"]["lines"].as_array().unwrap().len(), 257);
        assert_eq!(v["summary"]["points"][0][0], f64::from(shift) / 4294967296.);
    }
    for input in [
        json!({"count":0,"shift_x":0,"shift_y":0}),
        json!({"count":16,"shift_x":-1,"shift_y":0}),
        json!({"count":4097,"shift_x":0,"shift_y":0}),
    ] {
        assert!(run_example("sobol-2d", &input.to_string()).is_err());
    }
}
