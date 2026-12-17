//! 独立几何回归。外框 6×3 m，两净孔各 2.25×2 m，材料面积 9 m²。
use rcmg_cad::api::modeling::generated::{JoinedSweepError, SweepResult, sweep_polyline_region};
use rcmg_core::XY;
use rcmg_curve::offset::stroke::OffsetJoin::{self, *};
use rcmg_geometry::Polygon2;
use std::collections::BTreeMap;

fn rect(l: f64, r: f64, h: f64) -> Polygon2<f64> {
    Polygon2::new(vec![
        XY::new(l, -h),
        XY::new(r, -h),
        XY::new(r, h),
        XY::new(l, h),
    ])
}
fn section() -> [Polygon2<f64>; 3] {
    [
        rect(-3., 3., 1.5),
        rect(-2.5, -0.25, 1.),
        rect(0.25, 2.5, 1.),
    ]
}
fn run(path: &[(f64, f64)], joins: &[OffsetJoin]) -> Result<SweepResult<f64>, JoinedSweepError> {
    let p: Vec<_> = path.iter().map(|&(x, y)| XY::new(x, y)).collect();
    sweep_polyline_region(&section(), &p, joins, 0.0001)
}
fn check(mesh: &SweepResult<f64>, holes: isize) -> f64 {
    let mut edges = BTreeMap::new();
    let mut volume = 0.;
    for t in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.vertices[i]);
        assert!((b - a).cross(c - a).length_squared() > 0.);
        volume += a.dot(b.cross(c)) / 6.;
        for (&i, &j) in t.iter().zip(t.iter().cycle().skip(1)) {
            let e = edges.entry((i.min(j), i.max(j))).or_insert([0; 2]);
            e[usize::from(i > j)] += 1;
        }
    }
    assert!(edges.values().all(|e| *e == [1, 1]));
    assert_eq!(
        mesh.vertices.len() as isize - edges.len() as isize + (mesh.indices.len() / 3) as isize,
        2 - 2 * holes
    );
    assert!(volume > 0.);
    volume
}
const PATH: [(f64, f64); 3] = [(-8., 0.), (0., 0.), (0., 8.)];
#[test]
fn corners_match_outer_cut_inner_intersection_and_signed_volume() {
    let root = 2_f64.sqrt();
    // 直角每层从尖角减去 k·偏距²，外截面扣除两孔后为 14.625 k m³。
    for (style, k, extent) in [
        (Miter { limit: 2. }, 0., 3. * root),
        (Bevel, 0.5, 3. / root),
        (Square, 0.5 * (2. - root).powi(2), 3.),
        (Round, 1. - std::f64::consts::FRAC_PI_4, 3.),
    ] {
        for sign in [-1., 1.] {
            let m = run(&PATH.map(|(x, z)| (x, z * sign)), &[style]).unwrap();
            let volume = check(&m, 2);
            let support = m
                .vertices
                .iter()
                .map(|p| (p.x - sign * p.z) / root)
                .fold(f64::NEG_INFINITY, f64::max);
            assert!((support - extent).abs() <= 0.000101, "{style:?} {support}");
            assert!(
                (volume - (144. - 14.625 * k)).abs() < 0.001,
                "{style:?} {volume}"
            );
            for x in [0.25, 2.5, 3.] {
                assert!(m.vertices.iter().any(|p| p.x == -x && p.z == sign * x));
            }
        }
    }
}
#[test]
fn mixed_joins_straight_axis_and_miter_fallback() {
    assert_eq!(run(&PATH, &[Miter { limit: 1.2 }]), run(&PATH, &[Square]));
    check(
        &run(
            &[(-8., 0.), (0., 0.), (0., 9.), (10., 9.), (10., 16.)],
            &[Round, Square, Bevel],
        )
        .unwrap(),
        2,
    );
    let m = run(&[(-8., 0.), (0., 0.), (8., 0.)], &[Round]).unwrap();
    assert!((check(&m, 2) - 144.).abs() < 1e-9);
    let p = PATH.map(|(x, y)| XY::new(x, y));
    for profile in [
        vec![rect(-2., 2., 1.)],
        vec![rect(-3., 3., 1.5), rect(-2., 2., 1.)],
        vec![rect(0.5, 2., 1.)],
    ] {
        let mesh = sweep_polyline_region(&profile, &p, &[Round], 0.005).unwrap();
        check(&mesh, profile.len() as isize - 1);
    }
}
#[test]
fn reject_collapsed_rails_distant_overlap_and_invalid_section() {
    use JoinedSweepError::*;
    for path in [
        vec![(0., 0.), (0., 0.)],
        vec![(0., 0.), (8., 0.), (0., 0.)],
        vec![(0., 0.), (f64::INFINITY, 0.)],
    ] {
        assert_eq!(run(&path, &[Round]), Err(InvalidPath));
    }
    for path in [
        vec![(0., 0.), (2., 0.), (2., 9.)],
        vec![(0., 0.), (10., 0.), (10., 5.), (0., 5.)],
        vec![(0., 0.), (12., 0.), (12., 12.), (2., 12.), (2., -8.)],
    ] {
        assert_eq!(run(&path, &[Square]), Err(OverlappingPath));
    }
    let p = PATH.map(|(x, y)| XY::new(x, y));
    assert_eq!(
        sweep_polyline_region(&section(), &p, &[Round], 1e-20),
        Err(BudgetExceeded)
    );
    for hole in [rect(3., 5., 1.), rect(2., 4., 1.), rect(1., 3., 1.)] {
        assert_eq!(
            sweep_polyline_region(&[rect(-3., 3., 1.5), hole], &p, &[Round], 0.01),
            Err(InvalidProfile)
        );
    }
}
