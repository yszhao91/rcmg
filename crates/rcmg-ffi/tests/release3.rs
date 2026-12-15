//! 与安装包的 Node、浏览器与 Worker 共用同一组输入和独立解析解。长度 m。
#![cfg(feature = "javascript")]
use rcmg_ffi::javascript::{arcs::*, sketch::ConstraintSketch};

#[test]
fn finite_arc_matches_installed_package_contract() {
    let arc = [0., 0., 0., 0., -1., 0., 0., 1., 0., 0., 0., 1.];
    let p = project_circular_arc(&arc, false, &[2., 0., 0.]).unwrap();
    assert!((p[0] - 0.5).abs() < 1e-12 && (p[4] - 1.).abs() < 1e-12 && p[5] == 2.);
    let split = split_circular_arc(&arc, false, 0.5).unwrap();
    assert_eq!(split.len(), 24);
    assert!((split[6] - 1.).abs() < 1e-12 && (split[15] - 1.).abs() < 1e-12);
    let trim = trim_circular_arc(&arc, true, 0.25, 0.75).unwrap();
    assert!((trim[3] + std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12);
    let hits =
        intersect_circular_arc_line(&arc.map(|n| n as f32), false, &[1., -2., 1., -1.], 1, 1e-5)
            .unwrap();
    assert_eq!(hits.len(), 6);
    assert!(hits[0] > 0. && (hits[2] - 2.).abs() < 1e-5 && hits[5] == 1.);
}

#[test]
fn arc_dimension_crosses_semicircle_and_conflict_is_isolated() {
    let mut s = ConstraintSketch::new();
    let a = s.add_point(-1., 0., true).unwrap();
    let b = s.add_point(1., 0., true).unwrap();
    let c = s.add_point(0., 0., false).unwrap();
    s.arc_radii(c, a, b).unwrap();
    let h = s.arc_sagitta(c, a, b, true, 0.5).unwrap();
    let d = s.add_point(3., 0., true).unwrap();
    let e = s.add_point(5., 0., true).unwrap();
    let f = s.add_point(4., 0., false).unwrap();
    s.arc_radii(f, d, e).unwrap();
    s.arc_sagitta(f, d, e, true, 0.5).unwrap();
    let result = s.solve().unwrap();
    assert!(result.converged() && result.remaining_dof() == 0 && result.region_count() == 2);
    let mut old = s.fork();
    for v in [0.8, 1., 1.25, 1.5, 0.5] {
        let r = s.edit_lengths(&[h as u32], &[v]).unwrap();
        assert!(r.converged() && r.region_count() == 1 && r.remaining_dof() == 0);
        assert!((s.points_m()[11] + 0.75).abs() < 1e-4);
        assert!((s.points_m()[5] - (v - 1. / v) * 0.5).abs() < 1e-4);
    }
    old.distance(a, b, 3.).unwrap();
    let conflict = old.solve().unwrap();
    assert!(
        !conflict.converged()
            && !conflict.diagnostics().is_empty()
            && !conflict.point_regions().is_empty()
    );
    assert!((old.points_m()[5] + 0.75).abs() < 1e-4);
}
