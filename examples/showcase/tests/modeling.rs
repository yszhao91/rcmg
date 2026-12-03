//! 独立解析面积、体积、稳定身份与材料连接性；不只检查截图或执行成功。
use serde_json::{Value, json};
fn run(id: &str, v: Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &v.to_string()).unwrap()).unwrap()
}
fn near(a: &Value, b: f64, tolerance: f64) {
    let actual = a.as_f64().unwrap();
    assert!((actual - b).abs() < tolerance, "{actual} != {b}");
}
#[test]
fn open_strokes_close_once_and_nested_or_crossing_regions_keep_material_area() {
    for scale in [0.5_f64, 1., 2.] {
        let input = json!({"scale":scale,"distance":0.5});
        let out = run("model-line-loop", input.clone());
        let frames = out["frames"].as_array().unwrap();
        for frame in &frames[..3] {
            assert_eq!(frame["summary"]["faces"], 0);
        }
        assert_eq!(frames[3]["summary"]["faces"], 1);
        near(&frames[3]["summary"]["area_m2"], 4. * scale * scale, 1e-5);
        let first_edge = &frames[0]["summary"]["edge_ids"][0];
        assert!(
            frames[3]["summary"]["edge_ids"]
                .as_array()
                .unwrap()
                .contains(first_edge)
        );
        for (id, faces, area) in [
            ("model-nested-loops", 3, 16.),
            ("model-self-crossing", 2, 4.),
            ("model-cross-faces", 4, 16.),
        ] {
            let r = run(id, input.clone());
            assert_eq!(r["summary"]["final"]["faces"], faces);
            near(
                &r["summary"]["final"]["area_m2"],
                area * scale * scale,
                1e-4,
            );
        }
    }
}
#[test]
fn cap_patch_adds_expected_volume_to_same_solid_and_neighbor_is_unmodified() {
    for scale in [0.5_f64, 1., 2.] {
        for id in ["model-patch-pull", "model-scene-scope"] {
            let r = run(id, json!({"scale":scale,"distance":0.5}));
            let f = r["frames"].as_array().unwrap();
            let initial = &f[1]["summary"];
            let last = &r["summary"]["final"];
            near(&initial["volume_m3"], scale.powi(3), 1e-5);
            near(&last["volume_m3"], 1.125 * scale.powi(3), 1e-5);
            assert_eq!(initial["solid_ids"], last["solid_ids"]);
            if id.ends_with("scope") {
                for frame in f {
                    assert_eq!(
                        frame["summary"]["unmodified_neighbor"],
                        f[0]["summary"]["unmodified_neighbor"]
                    );
                }
            }
        }
    }
}
#[test]
fn exact_boolean_relations_match_known_volumes_and_empty_regularized_intersections() {
    for (relation, volumes) in [
        ("overlap", [7., 1., 3.]),
        ("disjoint", [5., 0., 4.]),
        ("contained", [4., 0.5, 3.5]),
        ("equal", [4., 4., 0.]),
        ("touching", [6., 0., 4.]),
    ] {
        for (op, expected) in ["union", "intersection", "difference"]
            .into_iter()
            .zip(volumes)
        {
            let r = run(
                "boolean-exact-relations",
                json!({"scale":1,"operation":op,"relation":relation}),
            );
            let s = &r["summary"]["steps"][0];
            near(&s["volume_m3"], expected, 1e-5);
            assert_eq!(s["audit_present"], expected > 0.);
            if expected == 0. {
                assert_eq!(s["solids"], 0);
            }
            if relation == "contained" && op == "difference" {
                assert_eq!(s["solids"], 1);
                assert_eq!(s["shells"], 2);
            }
        }
    }
}
#[test]
fn sequential_cutters_cavity_and_analytic_hole_match_independent_volume_oracles() {
    for scale in [0.5_f64, 1., 2.] {
        let r = run(
            "boolean-exact-cutters",
            json!({"scale":scale,"cutters":3,"operation":"difference"}),
        );
        for (i, step) in r["summary"]["steps"].as_array().unwrap().iter().enumerate() {
            near(
                &step["volume_m3"],
                (4. - 0.4 * (i + 1) as f64) * scale.powi(3),
                3e-5,
            );
            assert_eq!(step["solids"], i + 2);
        }
        let r = run(
            "boolean-exact-cavity",
            json!({"scale":scale,"operation":"difference"}),
        );
        near(
            &r["summary"]["steps"][0]["volume_m3"],
            3.5 * scale.powi(3),
            1e-5,
        );
        let r = run(
            "boolean-exact-cylinder",
            json!({"scale":scale,"radius":0.3,"operation":"difference"}),
        );
        let s = &r["summary"]["steps"][0];
        near(
            &s["volume_m3"],
            (4. - std::f64::consts::PI * 0.3_f64.powi(2)) * scale.powi(3),
            6e-4 * scale.powi(3),
        );
        assert_eq!(s["strategy"], "Analytic");
        assert_eq!(s["solids"], 1);
    }
}

#[test]
fn custom_concave_strokes_and_patch_parameters_change_real_geometry() {
    let points = [[0., 0.], [2., 0.], [2., 1.], [1., 1.], [1., 2.], [0., 2.]];
    let mut strokes = (0..points.len())
        .map(|i| [points[i], points[(i + 1) % points.len()]])
        .collect::<Vec<_>>();
    strokes.push([points[1], points[0]]);
    let r = run("model-line-loop", json!({"scale":1,"strokes_m":strokes}));
    near(&r["summary"]["final"]["area_m2"], 3., 1e-5);
    assert_eq!(r["summary"]["final"]["faces"], 1);
    assert_eq!(r["summary"]["final"]["operation"]["no_op"], true);
    let r = run(
        "model-patch-pull",
        json!({"scale":1,"distance":0.4,"patch_fraction":[0.1,0.2,0.6,0.8]}),
    );
    near(&r["summary"]["final"]["volume_m3"], 1.12, 1e-5);
}

#[test]
fn pushing_patch_inward_and_through_keeps_same_material_solid() {
    for distance in [-0.5, -1.] {
        let r = run("model-patch-pull", json!({"scale":1,"distance":distance}));
        near(
            &r["summary"]["final"]["volume_m3"],
            1. + 0.25 * distance,
            1e-5,
        );
        assert_eq!(r["summary"]["final"]["solids"], 1);
        assert_eq!(
            r["frames"][1]["summary"]["solid_ids"],
            r["summary"]["final"]["solid_ids"]
        );
    }
}
