//! 用已知解析几何和不变性检查原核回执，不以converged布尔值代替正确性。
use serde_json::{Value, json};
use std::collections::BTreeSet;
fn catalog() -> Value {
    serde_json::from_str(include_str!("../../../docs/examples/catalog.json")).unwrap()
}
fn run(id: &str, input: &Value) -> Value {
    serde_json::from_str(&rcmg_showcase::run_example(id, &input.to_string()).unwrap()).unwrap()
}
fn input() -> Value {
    json!({"scale":1,"perturbation":0.15,"angle":0.8,"iterations":200,"method":"auto"})
}
fn parameters(value: &Value) -> Vec<Vec<f64>> {
    serde_json::from_value(value["summary"]["after_parameters"].clone()).unwrap()
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 8e-5, "{a} != {b}");
}
fn distance(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt()
}

#[test]
fn every_current_constraint_variant_has_a_real_native_case_and_fixed_entities_stay_fixed() {
    let original = include_str!("../../../crates/rcmg-cad/src/constraints/types/constraint.rs");
    let variants = original
        .lines()
        .filter_map(|line| {
            let (name, _) = line.strip_prefix("    ")?.split_once(" {")?;
            (!name.contains(' ') && name.chars().next()?.is_ascii_uppercase())
                .then(|| name.to_owned())
        })
        .collect::<BTreeSet<_>>();
    let mut covered = BTreeSet::new();
    for entry in catalog()["examples"].as_array().unwrap() {
        let Some(id) = entry["runtime"]["case_id"]
            .as_str()
            .filter(|id| id.starts_with("constraint-"))
        else {
            continue;
        };
        for (name, inp) in entry["runtime"]["presets"].as_object().unwrap() {
            let out = run(id, inp);
            let s = &out["summary"];
            assert_eq!(
                s["converged"],
                inp.get("expected_converged")
                    .cloned()
                    .unwrap_or(json!(true)),
                "{id}/{name}: {s}"
            );
            if s["converged"] == true {
                assert!(
                    s["normalized_residual"].as_f64().unwrap() < 1e-4,
                    "{id}/{name}"
                );
            }
            assert_eq!(out["frames"].as_array().unwrap().len(), 2);
            for fixed in s["fixed_entities"].as_array().unwrap() {
                let i = fixed.as_u64().unwrap() as usize;
                assert_eq!(
                    s["before_parameters"][i], s["after_parameters"][i],
                    "{id}: fixed {i}"
                );
            }
            if let Some(kind) = entry["constraint_variants"].as_array().unwrap().first() {
                assert_eq!(s["constraint"], *kind);
            }
            // 覆盖按实际执行成功的原约束种类统计，不能用重复预设按钮数量代替能力。
            for variant in entry["constraint_variants"].as_array().unwrap() {
                covered.insert(variant.as_str().unwrap().to_owned());
            }
        }
    }
    assert_eq!(covered, variants);
    assert_eq!(variants.len(), 57);
}

#[test]
fn distances_axes_coincidence_radii_and_line_relations_have_independent_oracles() {
    for scale in [0.5, 1., 2.] {
        let mut v = input();
        v["scale"] = json!(scale);
        for (id, axis) in [
            ("distance", None),
            ("distance-x", Some(0)),
            ("distance-y", Some(1)),
            ("distance-z", Some(2)),
        ] {
            let p = parameters(&run(&format!("constraint-{id}"), &v));
            near(
                axis.map_or_else(|| distance(&p[0], &p[1]), |a| (p[1][a] - p[0][a]).abs()),
                2. * scale,
            );
        }
        let p = parameters(&run("constraint-coincident", &v));
        near(distance(&p[0], &p[1]), 0.);
        for id in ["radius", "diameter"] {
            let p = parameters(&run(&format!("constraint-{id}"), &v));
            near(p[0][3], scale);
        }
        for id in ["parallel", "perpendicular", "equal-length"] {
            let p = parameters(&run(&format!("constraint-{id}"), &v));
            let a = (0..3).map(|i| p[0][i + 3] - p[0][i]).collect::<Vec<_>>();
            let b = (0..3).map(|i| p[1][i + 3] - p[1][i]).collect::<Vec<_>>();
            match id {
                "parallel" => near(a[0] * b[1] - a[1] * b[0], 0.),
                "perpendicular" => near(a.iter().zip(&b).map(|(a, b)| a * b).sum(), 0.),
                _ => near(
                    distance(&p[0][..3], &p[0][3..]),
                    distance(&p[1][..3], &p[1][3..]),
                ),
            }
        }
    }
}

#[test]
fn arc_branches_retain_equal_radii_and_requested_sweep() {
    for kind in ["arc-length-points", "arc-sweep-angle-points"] {
        for branch in ["minor", "reflex", "ccw", "cw"] {
            let angle = if branch == "reflex" { 5.5 } else { 0.8 };
            let mut v = input();
            v["branch"] = json!(branch);
            v["angle"] = json!(angle);
            let p = parameters(&run(&format!("constraint-{kind}"), &v));
            near(distance(&p[0], &p[1]), 1.);
            near(distance(&p[0], &p[2]), 1.);
            let oriented = (p[2][1] - p[0][1]).atan2(p[2][0] - p[0][0]);
            let sweep = if branch == "reflex" {
                std::f64::consts::TAU - oriented.abs()
            } else if branch == "cw" {
                (-oriented).rem_euclid(std::f64::consts::TAU)
            } else {
                oriented.rem_euclid(std::f64::consts::TAU)
            };
            near(sweep, angle);
        }
    }
}

#[test]
fn parameterized_curves_use_actual_evaluated_points_and_controls() {
    for shape in ["circle", "ellipse", "bezier"] {
        let mut v = input();
        v["curve"] = json!(shape);
        let p = parameters(&run("constraint-point-on-curve", &v));
        let expected = match shape {
            "circle" => {
                let theta = std::f64::consts::TAU * 0.4;
                vec![theta.cos(), theta.sin(), 0.]
            }
            "ellipse" => {
                let theta = std::f64::consts::TAU * 0.4;
                vec![2. * theta.cos(), theta.sin(), 0.]
            }
            _ => vec![-0.1952, 0.72, 0.],
        };
        near(distance(&p[2], &expected), 0.);
    }
    let p = parameters(&run("constraint-curve-control-point", &input()));
    near(distance(&p[1], &[-1., 0., 0.]), 0.);
}

#[test]
fn composites_drag_and_local_recompute_preserve_geometric_contracts() {
    let rect = run("constraint-system-rectangle", &input());
    assert_eq!(rect["scene"]["dimension"], 2);
    assert_eq!(rect["summary"]["parameter_dof"]["remaining"], 0);
    for (p, expected) in
        parameters(&rect)
            .iter()
            .zip([[0., 0., 0.], [2., 0., 0.], [2., 1.5, 0.], [0., 1.5, 0.]])
    {
        near(distance(p, &expected), 0.);
    }
    let tri = parameters(&run("constraint-system-trilateration", &input()));
    near(distance(&tri[3], &[0., 0., 5.]), 0.);
    let mut v = input();
    v["drag_target"] = json!([3, 4, 0]);
    let drag = run("constraint-system-drag", &v);
    let p = parameters(&drag);
    near(distance(&p[0], &p[1]), 5.);
    near(distance(&p[1], &[3., 4., 0.]), 0.);
    assert!(
        drag["summary"]["actual_methods"]
            .as_array()
            .unwrap()
            .contains(&json!("Hierarchical"))
    );
    near(drag["summary"]["transient_goals"][0].as_f64().unwrap(), 0.);
    v = input();
    v["affected_entities"] = json!([1]);
    let local = run("constraint-system-local-region", &v);
    let s = &local["summary"];
    assert_eq!(s["region_count"], 1);
    assert_eq!(
        &s["before_parameters"].as_array().unwrap()[4..],
        &s["after_parameters"].as_array().unwrap()[4..]
    );
}

#[test]
fn consistent_redundancy_is_distinct_from_conflict_and_budget_exhaustion() {
    let redundant = run("constraint-system-redundant", &input());
    assert_eq!(redundant["summary"]["converged"], true);
    assert_eq!(
        redundant["summary"]["parameter_dof"]["redundant_equations"],
        1
    );
    let conflict = run("constraint-system-conflict", &input());
    assert_eq!(conflict["summary"]["converged"], false);
    assert!(conflict["summary"]["normalized_residual"].as_f64().unwrap() > 0.1);
    let mut v = input();
    v["iterations"] = json!(1);
    v["max_step"] = json!(0.05);
    let budget = run("constraint-system-budget", &v);
    assert_eq!(budget["summary"]["converged"], false);
    assert_eq!(budget["summary"]["termination"], "MaxIterations");
    v["iterations"] = json!(200);
    v["max_step"] = json!(8);
    assert_eq!(
        run("constraint-system-budget", &v)["summary"]["converged"],
        true
    );
}

#[test]
fn invalid_scope_indices_cannot_wrap_into_valid_entities_on_wasm() {
    for ids in [
        json!([]),
        json!([4294967297_u64]),
        json!([-1]),
        json!([1.5]),
    ] {
        let mut v = input();
        v["affected_entities"] = ids;
        assert!(
            rcmg_showcase::run_example("constraint-system-local-region", &v.to_string()).is_err()
        );
    }
}

#[test]
fn angle_mirror_and_arc_to_segment_independent_values() {
    for angle in [0.3_f64, 1.1, 2.5] {
        for mirror in [true, false] {
            let v = run(
                "constraint-equal-angle-points",
                &json!({"iterations":200,"reference_rad":angle,"mirror":mirror}),
            );
            assert_eq!(v["summary"]["converged"], true);
            let p = parameters(&v);
            assert_eq!(v["summary"]["parameter_dof"]["remaining"], 0);
            near(p[5][0], 1.5 + angle.cos());
            near(p[5][1], if mirror { -angle.sin() } else { angle.sin() });
        }
    }
    for (r, ratio, offset) in [(0.5, 0.5, -0.25), (1., 1., 0.), (1.5, 2., 0.5)] {
        let v = run(
            "constraint-curve-length-relation",
            &json!({"iterations":200,"radius_m":r,"ratio":ratio,"offset_m":offset}),
        );
        assert_eq!(v["summary"]["converged"], true);
        let p = parameters(&v);
        assert_eq!(v["summary"]["parameter_dof"]["remaining"], 0);
        let half = (r * std::f64::consts::FRAC_PI_2 * ratio + offset) * 0.5;
        for (i, x) in [(0, -half), (3, half)] {
            near(p[0][i], x);
            near(p[0][i + 1], -0.35);
            near(p[0][i + 2], 0.);
        }
        near(
            distance(&p[0][0..3], &p[0][3..6]),
            r * std::f64::consts::FRAC_PI_2 * ratio + offset,
        );
    }
}
