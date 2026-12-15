//! 以独立的两圆方程、水平半圆及闭合实体体积核对双线铁路墩。
use super::solve;
use rcmg_cad::api::modeling::civil::CivilDesign;
use rcmg_topo::SurfaceGeometry;
use serde_json::json;

#[test]
fn railway_profile_and_caps() {
    for (h, b, d, rise, stub) in [
        (7., 6., 2., 3.1, 0.),
        (5., 5.6, 1.8, 2.4, 0.05),
        (14., 6.6, 2.4, 4.3, 5.),
        (5., 6., 2., 4.3, 2.8),
    ] {
        let args = json!({"height_m":h,"body_width_m":b,"body_depth_m":d,
           "transition_m":rise,"pad_spacing_m":5.,"pile_stub_m":stub});
        let s = solve("civil-railway", args.clone());
        assert_eq!(s["components"], if stub == 0. { 6 } else { 14 });
        let gap = 1.5_f64 - 0.7_f64.hypot(1.2);
        assert!((s["pad_edge_clearance_m"].as_f64().unwrap() - gap).abs() < 1e-5);
        let mut spec = args;
        spec["family"] = json!("railway");
        let m = serde_json::from_value::<CivilDesign>(spec)
            .unwrap()
            .build()
            .unwrap();
        let mut n = 0;
        let mut error = 0_f64;
        for (id, body) in &m.bodies {
            if id.ends_with("/stem") {
                for face in &body.faces {
                    let SurfaceGeometry::Nurbs(f) = &face.surface else {
                        continue;
                    };
                    n += 1;
                    for j in 0..=161 {
                        for i in 0..=8 {
                            let p = f.evaluate(i as f32 / 8., j as f32 / 161.);
                            let y = (p.y as f64 - h + 0.32 + rise).max(0.);
                            let at = |base: f64, top: f64| {
                                let delta = (top - base) / 2.;
                                let q = (rise * rise + delta * delta) / (2. * delta);
                                base / 2. + q - (q * q - y * y).sqrt()
                            };
                            let r = at(d, 3.);
                            let dx = ((p.x as f64).abs() - at(b, 7.8) + r).max(0.);
                            error = error.max((dx.hypot(p.z as f64) - r).abs());
                        }
                    }
                }
            }
            if id.contains("/cap-") {
                let side = if id.ends_with("right") { 1. } else { -1. };
                for v in &body.vertices {
                    let p = v.point;
                    let x = side * p.x;
                    assert!((p.y as f64 - h).abs() < 0.321 && x >= 0.589);
                    assert!(((x - 2.4).max(0.).hypot(p.z) - 1.5).abs() < 1e-4);
                }
            }
        }
        assert_eq!(n, 6);
        println!("railway height={h} m, width={b} m, depth={d} m, max section deviation={error} m");
        assert!(error < 2e-5, "{error}");
    }
}
