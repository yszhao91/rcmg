//! 薄绑定只验布局/来源/预算和独立可算材料；算法原回归仍由Topo维护。
use super::*;

const A: [f64; 8] = [0., 0., 2., 0., 2., 2., 0., 2.];
const B: [f64; 8] = [1., 1., 3., 1., 3., 3., 1., 3.];

#[test]
fn all_operations_preserve_arrays_area_and_sources() {
    for (operation, area) in [
        (PlanarBooleanOperation::Union, 7.),
        (PlanarBooleanOperation::Intersection, 1.),
        (PlanarBooleanOperation::Difference, 3.),
        (PlanarBooleanOperation::Xor, 6.),
    ] {
        let mut options = PlanarBooleanOptions::new(1e-9);
        options.operation = operation;
        let r = run(&A, &[4], &B, &[4], &options).unwrap();
        // 原核返回面积估计；用原1e-9m容差及解析周长界验收，不要求逐位等于整数。
        assert!((r.area_m2() - area).abs() <= options.tolerance_m * 16.);
        assert_eq!(
            r.ring_ends().last().copied().unwrap() as usize,
            r.coordinates().len() / 2
        );
        assert_eq!(
            r.region_ends().last().copied().unwrap() as usize,
            r.ring_ends().len()
        );
        assert_eq!(r.edge_source_ends().len(), r.coordinates().len() / 2);
        assert_eq!(r.source_edges().len() / 3, r.source_parameters().len() / 2);
        assert_eq!(
            r.edge_source_ends().last().copied().unwrap() as usize,
            r.source_edges().len() / 3
        );
        assert!(
            r.source_edges()
                .as_chunks::<3>()
                .0
                .iter()
                .all(|s| s[0] <= 1 && s[1] == 0 && s[2] < 4)
        );
        let bytes = r.coordinates().len() * 8
            + r.ring_ends().len() * 4
            + r.region_ends().len() * 4
            + r.edge_source_ends().len() * 4
            + r.source_edges().len() * 4
            + r.source_parameters().len() * 8;
        assert_eq!(r.output_bytes() as usize, bytes);
        assert!(r.work_units() > 0);
    }
}

#[test]
fn twenty_four_holes_remain_separate_and_keep_original_contours() {
    let outside = [0., 0., 40., 0., 40., 20., 0., 20.];
    let mut holes = Vec::new();
    let mut ends = Vec::new();
    for row in 0..4 {
        for col in 0..6 {
            let (x, y) = (2. + col as f64 * 5., 2. + row as f64 * 4.);
            holes.extend([x, y, x + 1., y, x + 1., y + 1., x, y + 1.]);
            ends.push((holes.len() / 2) as u32);
        }
    }
    let r = run(
        &outside,
        &[4],
        &holes,
        &ends,
        &PlanarBooleanOptions::new(1e-9),
    )
    .unwrap();
    assert!((r.area_m2() - (800. - 24.)).abs() <= 1e-9 * (120. + 24. * 4.));
    assert_eq!(r.region_ends(), vec![25]);
    assert_eq!(r.ring_ends().len(), 25);
    let contours = r
        .source_edges()
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|s| s[0] == 1)
        .map(|s| s[1])
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(contours, (0..24).collect());
}

#[test]
fn layout_geometry_and_capacity_failures_are_not_empty_success() {
    let options = PlanarBooleanOptions::new(1e-9);
    for (xy, ends) in [
        (&A[..7], &[4][..]),
        (&A[..], &[3][..]),
        (&A[..], &[4, 3][..]),
        (&A[..], &[0, 4][..]),
    ] {
        assert!(run(xy, ends, &B, &[4], &options).is_err());
    }
    let mut options = options;
    options.max_input_vertices = 7.;
    assert!(run(&A, &[4], &B, &[4], &options).is_err());
    options.max_input_vertices = 8.;
    options.max_work = 0.;
    assert!(run(&A, &[4], &B, &[4], &options).is_err());
    options.max_work = 100_000.;
    options.max_output_bytes = 1.;
    assert!(run(&A, &[4], &B, &[4], &options).is_err());
    options.max_output_bytes = 100_000.;
    options.tolerance_m = f64::NAN;
    assert!(run(&A, &[4], &B, &[4], &options).is_err());
    options.tolerance_m = 1e-9;
    let mut bad = A;
    bad[0] = f64::INFINITY;
    assert!(run(&bad, &[4], &B, &[4], &options).is_err());
}

#[test]
fn empty_material_is_normal_and_copied_arrays_outlive_result() {
    let mut options = PlanarBooleanOptions::new(1e-9);
    let r = run(&A, &[4], &A, &[4], &options).unwrap();
    assert!(r.coordinates().is_empty());
    assert_eq!(r.area_m2(), 0.);
    options.operation = PlanarBooleanOperation::Union;
    let r = run(&A, &[4], &[], &[], &options).unwrap();
    let coordinates = r.coordinates();
    drop(r);
    assert_eq!(coordinates.len(), 8);
    assert!(coordinates.iter().all(|v| v.is_finite()));
}

#[test]
fn js_number_budgets_do_not_truncate_or_wrap() {
    for value in [-1., 1.5, f64::NAN, f64::INFINITY, u32::MAX as f64 + 1.] {
        let mut options = PlanarBooleanOptions::new(1e-9);
        options.max_work = value;
        assert!(
            run(&A, &[4], &B, &[4], &options)
                .err()
                .unwrap()
                .starts_with("options:")
        );
    }
}
