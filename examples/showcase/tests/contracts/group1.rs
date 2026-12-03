use super::support::*;
#[test]
fn sat_separation_and_penetration() {
    let r = run("sat-collision", json!({"offset":[1,0.5],"size":2}));
    assert_eq!(r["summary"]["intersects"], true);
    close(&r["summary"]["depth"], 1., 1e-6);
    assert_eq!(
        run("sat-collision", json!({"offset":[4,0],"size":2}))["summary"]["intersects"],
        false
    );
}
#[test]
fn boolean_operations_preserve_box_set_volumes() {
    for (op, expected) in [
        ("union", 1.875),
        ("intersection", 0.125),
        ("difference", 0.875),
        ("xor", 1.75),
    ] {
        let r = run(
            "solid-boolean",
            json!({"operation":op,"offset":[0.5,0.5,0.5],"side":1}),
        );
        assert!((volume(&r) - expected).abs() < 1e-4, "{op}: {}", volume(&r));
        assert_eq!(r["summary"]["topology_rebuilt"], true);
    }
}
#[test]
fn subdivision_tracks_actual_output() {
    for n in 1..=3 {
        let r = run("loop-subdivision", json!({"iterations":n}));
        assert_eq!(r["summary"]["output_triangles"], 2 * 4u64.pow(n));
        assert_eq!(
            r["scene"]["triangles"].as_array().unwrap().len(),
            (2 * 4u64.pow(n)) as usize
        );
    }
}
#[test]
fn rational_surface_has_known_center() {
    let r = run("nurbs-surface", json!({"height":2,"resolution":8}));
    for (i, x) in [1., 1., 0.5].iter().enumerate() {
        close(&r["summary"]["center"][i], *x, 1e-6);
    }
}
#[test]
fn simd_agrees_with_scalar_oracle() {
    let r = run("simd-lanes", json!({"a":[1,2,3,4],"b":[4,3,2,1]}));
    assert_eq!(r["summary"]["product"], json!([4., 6., 6., 4.]));
    assert_eq!(r["summary"]["sum"], json!([5., 5., 5., 5.]));
}
#[test]
fn pca_normal_is_perpendicular_to_plane() {
    let r = run("pointcloud-normal", json!({"slope_x":2,"slope_y":-1}));
    let n = &r["summary"]["normal"];
    let dot = (-2. * n[0].as_f64().unwrap() + n[1].as_f64().unwrap() + n[2].as_f64().unwrap())
        .abs()
        / 6f64.sqrt();
    assert!((dot - 1.).abs() < 1e-5);
}
