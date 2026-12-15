//! 用解析面积与支点阵列独立核对工程装配。示例尺寸均为 m。
#[path = "civil/railway.rs"]
mod railway;
use rcmg_showcase::run_example;
use serde_json::{Value, json};
use std::{collections::HashSet, f64::consts::PI};

fn solve(case: &str, input: Value) -> Value {
    let output =
        run_example(case, &input.to_string()).unwrap_or_else(|e| panic!("{case} {input} {e:?}"));
    let mut data: Value = serde_json::from_str(&output).unwrap();
    if case == "civil-railway" {
        let joins: Vec<_> = data["scene"]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["tangent_join"] == true)
            .collect();
        assert_eq!(joins.len(), 6);
        for l in joins {
            let points = l["points"].as_array().unwrap();
            assert!(points[0][1].as_f64().unwrap().abs() < 1e-5);
            assert!(points.last().unwrap()[1].as_f64().unwrap() > 4.6);
        }
    }
    let result = data["summary"].take();
    assert_eq!(result["section"]["remaining_dof"], 0);
    let parts = result["parts"].as_array().unwrap();
    let names = parts
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect::<HashSet<_>>();
    assert_eq!(names.len(), parts.len());
    assert!(data["scene"]["triangles"].as_array().unwrap().len() > parts.len() * 8);
    assert_eq!(
        data["frames"].as_array().unwrap().last().unwrap()["scene"],
        data["scene"]
    );
    result
}
fn near(value: &Value, x: f64) {
    let y = value.as_f64().unwrap();
    assert!((x - y).abs() <= 1e-4 * x.abs().max(1.), "{x} vs {y}");
}

#[test]
fn arch_area_volume_and_crown() {
    for [w, h, t, l, c] in [
        [5., 2., 0.25, 3., 0.2],
        [10., 3.5, 0.5, 8., 0.4],
        [14., 6., 0.85, 12., 0.7],
        [8.77, 3.83, 0.41, 5.13, 0.28],
    ] {
        let s = solve(
            "civil-portal",
            json!({"clear_width_m":w,"wall_height_m":h,"lining_m":t,"length_m":l,"collar_m":c}),
        );
        let r = w / 2.;
        let band = |th| 2. * th * h + 0.5 * PI * th * (2. * r + th);
        near(&s["clear_height_m"], h + r);
        near(&s["opening_m2"], w * h + 0.5 * PI * r * r);
        near(&s["parts"][0]["volume_m3"], band(t) * l);
        near(
            &s["volume_m3"],
            band(t) * l
                + band(t + c) * 0.5
                + 0.27 * w * h * 0.64
                + 2. * (r + t + c) * t * (l + 0.5),
        );
        assert_eq!(s["components"], 5);
    }
}

#[test]
fn shared_pier_section_and_parametric_spans() {
    for [w, h, t, o, d] in [
        [3., 3., 1.5, 1.4, 0.7],
        [5., 6., 1., 2., 1.2],
        [7., 10., 0.7, 3., 1.6],
    ] {
        let mut v =
            json!({"column_spacing_m":w,"height_m":h,"shaft_m":t,"overhang_m":o,"cap_depth_m":d});
        let pier = solve("civil-pier", v.clone());
        near(&pier["cap_width_m"], w + 2. * o);
        near(&pier["cap_top_m"], h + d);
        near(
            &pier["parts"][1]["volume_m3"],
            shaft_volume(h, 0.4 * t, t * 0.5, 0.22 * h, t * 0.16),
        );
        assert_eq!(pier["components"], 7);
        for (n, span) in [(1, 8.), (2, 12.7), (3, 22.)] {
            v["span_count"] = json!(n);
            v["span_m"] = json!(span);
            let s = solve("civil-viaduct", v.clone());
            assert_eq!(s["components"], 7 * (n + 1) + 3 * n + 3);
            near(&s["length_m"], span * n as f64);
            for i in 0..=n {
                near(&s["stations_m"][i], (i as f64 - n as f64 * 0.5) * span);
            }
            assert_eq!(s["section"], pier["section"]);
        }
    }
}

#[test]
fn invalid_parameters_rejected_before_modeling() {
    assert!(
        run_example("civil-portal", r#"{"clear_width_m":4.9}"#)
            .unwrap_err()
            .contains("missing field")
    );
    let mut v = json!({"column_spacing_m":4.,"height_m":4.,"shaft_m":1.,"overhang_m":1.5,"cap_depth_m":1.2,"span_m":9.});
    for n in [0., 1.5, 4.] {
        v["span_count"] = json!(n);
        assert!(run_example("civil-viaduct", &v.to_string()).is_err());
    }
    assert!(
        run_example("civil-portal", r#"{"clear_width_m":4.9,"wall_height_m":3.3,"lining_m":0.5,"length_m":8.0,"collar_m":0.4}"#)
            .unwrap_err()
            .contains("clear_width_m")
    );
}

#[test]
fn civil_type_matrix() {
    for style in ["wing", "facade", "twin", "ribbed"] {
        let s = solve(
            "civil-portal",
            json!({"portal_type":style,"clear_width_m":10.,"wall_height_m":3.3,"lining_m":0.5,"length_m":8.,"collar_m":0.4}),
        );
        let n = if style == "twin" { 2 } else { 1 };
        near(&s["opening_m2"], (33. + 12.5 * PI) * n as f64);
        assert_eq!(s["bore_centers_m"].as_array().unwrap().len(), n);
    }
    for style in ["twin", "v_frame", "hammerhead", "trestle"] {
        for deck in ["through_arch", "truss", "box_girder", "girder"] {
            let s = solve(
                "civil-viaduct",
                json!({"pier_type":style,"bridge_type":deck,"span_count":2,"span_m":14.,"column_spacing_m":5.,"height_m":5.,"shaft_m":1.,"overhang_m":2.,"cap_depth_m":1.}),
            );
            assert_eq!(s["bridge_type"], deck);
            if deck == "through_arch" {
                let rise = 0.24 * 14.;
                near(&s["arch"]["radius_m"], (49. + rise * rise) / (2. * rise));
                assert_eq!(s["arch"]["remaining_dof"], 0);
            }
        }
    }
}

#[test]
fn oblique_and_compound_portals() {
    for style in ["three_center", "oblique"] {
        let s = solve(
            "civil-portal",
            json!({"portal_type":style,"clear_width_m":10.,"wall_height_m":3.3,"lining_m":0.5,"length_m":8.,"collar_m":0.4}),
        );
        near(&s["clear_height_m"], 3.3 + 2.4 + 2.6 * (2f64.sqrt() - 1.));
        assert!(s["opening_m2"].as_f64().unwrap() < 33. + 12.5 * PI);
    }
}

// 直接读取实际实体边，检查斜切平面、弧段半径与端环工程量。
#[test]
fn oblique_cut_on_rational_edges() {
    use rcmg_cad::api::modeling::civil::CivilDesign;
    use rcmg_topo::CurveGeometry;
    for [w, h, t, l, q, k] in [
        [5., 2., 0.25, 3., 0.35, 0.85],
        [10., 3.5, 0.5, 8., 0.48, 0.62],
        [14., 6., 0.85, 12., 0.8, 0.15],
    ] {
        let input = json!({"family":"portal","portal_type":"oblique","clear_width_m":w,"wall_height_m":h,"lining_m":t,"length_m":l,"collar_m":0.4,"shoulder_ratio":q,"cut_slope":k});
        let assembly = serde_json::from_value::<CivilDesign>(input)
            .unwrap()
            .build()
            .unwrap();
        let report = &assembly.summary;
        let offset = report["compound"]["toe_m"].as_f64().unwrap();
        let a = w * 0.5 * q;
        let dx = w * 0.5 - a;
        let b = a + dx * 2f64.sqrt();
        let mut checked = 0;
        for edge in &assembly.bodies[1].1.edges {
            let CurveGeometry::Nurbs(curve) = &edge.curve else {
                continue;
            };
            let p = curve.evaluate(0.5);
            if (p.z as f64 + k * p.y as f64 - offset).abs() > 1e-4 {
                continue;
            }
            checked += 1;
            for j in 0..=16 {
                let p = curve.evaluate(j as f32 / 16.);
                let (x, y) = (p.x.abs() as f64, p.y as f64);
                assert!((p.z as f64 + k * y - offset).abs() < 1e-4);
                let small = (x - dx).hypot(y - h) - a;
                let big = x.hypot(y - h + dx) - b;
                assert!(
                    [small, big]
                        .iter()
                        .any(|r| r.abs() < 1e-4 || (r - t - 0.4).abs() < 1e-4)
                );
            }
        }
        assert_eq!(checked, 8);
        let wall = t + 0.4;
        // 周长积分，0.45 m 是端环沿 Z 的长度。边界积分采用离散三角模型。
        let volume = 0.45 * wall * (2. * h + 0.5 * PI * (a + b + wall));
        assert!((report["parts"][1]["volume_m3"].as_f64().unwrap() / volume - 1.).abs() < 0.002);
    }
}

// 逐高度对照水平圆端截面、正面与侧面母线，体积独立以截面积沿高度积分。
fn shaft_volume(h: f64, flat: f64, r: f64, rise: f64, delta: f64) -> f64 {
    let radius = (rise * rise + delta * delta) / (2. * delta);
    let count = 4096;
    (0..count)
        .map(|i| {
            let y = h * (i as f64 + 0.5) / count as f64;
            let v = (y - h + rise).max(0.);
            let a = r + radius - (radius * radius - v * v).sqrt();
            (PI * a + 2. * flat) * a * h / count as f64
        })
        .sum()
}

#[test]
fn constant_straight_and_two_semicircles_at_every_level() {
    use rcmg_cad::api::modeling::civil::CivilDesign;
    use rcmg_topo::SurfaceGeometry;
    for kind in ["hammerhead", "twin", "trestle"] {
        let design: CivilDesign =
            serde_json::from_value(json!({"family":"bridge","pier_type":kind,
      "column_spacing_m":5.,"height_m":7.,"shaft_m":1.1,"overhang_m":1.6,"cap_depth_m":1.2}))
            .unwrap();
        let model = design.build().unwrap();
        let body = &model.bodies[1].1;
        let (x0, flat, rise, delta) = if kind == "hammerhead" {
            (0., 1.6, 7. * 0.57, 1.08)
        } else {
            (-2.5, 0.44, 7. * 0.22, 0.176)
        };
        let q = (rise * rise + delta * delta) / (2. * delta);
        let expected = shaft_volume(7., flat, 0.55, rise, delta);
        let actual = model.summary["parts"][1]["volume_m3"].as_f64().unwrap();
        assert!(
            (actual / expected - 1.).abs() < 0.002,
            "{kind} volume {actual} vs {expected}"
        );
        let mut checked = 0;
        for face in &body.faces {
            let SurfaceGeometry::Nurbs(s) = &face.surface else {
                continue;
            };
            checked += 1;
            for i in 0..=16 {
                for j in 0..=32 {
                    let p = s.evaluate(i as f32 / 16., j as f32 / 32.);
                    let y = (p.y as f64 - 7. + rise).max(0.);
                    let r = 0.55 + q - (q * q - y * y).sqrt();
                    let dx = ((p.x as f64 - x0).abs() - flat * 0.5).max(0.);
                    assert!((dx.hypot(p.z as f64) - r).abs() < 2e-5, "{kind} {p:?}");
                }
            }
        }
        assert_eq!(checked, 6);
    }
}
