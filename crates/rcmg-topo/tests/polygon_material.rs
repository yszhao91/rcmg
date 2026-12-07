//! 材料域的独立面积/集合oracle，不以实现的绕数输出给自己作证。
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_topo::BooleanOp;
use rcmg_topo::polygon::*;

fn ring(points: &[[f64; 2]]) -> Polygon2<f64> {
    Polygon2::new(points.iter().map(|p| XY::new(p[0], p[1])).collect())
}
fn rect(x: f64, y: f64, w: f64, h: f64) -> Polygon2<f64> {
    ring(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]])
}
fn run(a: &[Polygon2<f64>], b: &[Polygon2<f64>], op: BooleanOp) -> PolygonSet {
    polygon_boolean(a, b, op, PolygonOptions::default()).unwrap()
}
fn area(set: &PolygonSet, expected: f64) {
    assert!(
        (set.area_m2().unwrap() - expected).abs() < 1e-8,
        "expected {expected}: {set:?}"
    );
}
#[test]
fn rectangle_all_operations_and_lineage() {
    let a = [rect(0., 0., 4., 3.)];
    let b = [rect(2., 1., 4., 4.)];
    for (op, expected) in [
        (BooleanOp::Union, 24.),
        (BooleanOp::Intersection, 4.),
        (BooleanOp::Difference, 8.),
        (BooleanOp::SymmetricDifference, 20.),
    ] {
        let result = run(&a, &b, op);
        area(&result, expected);
        for boundary in result.boundaries() {
            assert_eq!(boundary.sources.len(), boundary.polygon.vertices.len());
            for (i, sources) in boundary.sources.iter().enumerate() {
                assert!(!sources.is_empty());
                for source in sources {
                    let input = if source.operand == 0 { &a } else { &b };
                    let vertices = &input[source.contour].vertices;
                    let start = vertices[source.edge];
                    let end = vertices[(source.edge + 1) % vertices.len()];
                    for k in 0..2 {
                        let p = start + (end - start) * source.parameters[k];
                        let q =
                            boundary.polygon.vertices[(i + k) % boundary.polygon.vertices.len()];
                        assert!((p.x - q.x).abs() < 1e-8 && (p.y - q.y).abs() < 1e-8);
                    }
                }
            }
        }
    }
}
#[test]
fn holes_nested_islands_and_split_material() {
    let a = [rect(0., 0., 10., 10.), rect(2., 2., 6., 6.)];
    let b = [rect(4., -1., 2., 12.)];
    area(&run(&a, &b, BooleanOp::Intersection), 8.);
    let difference = run(&a, &b, BooleanOp::Difference);
    area(&difference, 56.);
    assert_eq!(difference.regions.len(), 2);
    let nested = normalize_polygons(
        &[a[0].clone(), a[1].clone(), rect(4., 4., 2., 2.)],
        PolygonOptions::default(),
    )
    .unwrap();
    area(&nested, 68.);
    assert_eq!(nested.regions.len(), 2);
    assert_eq!(
        nested.regions.iter().map(|r| r.holes.len()).sum::<usize>(),
        1
    );
}
#[test]
fn concave_contours() {
    let a = [ring(&[
        [0., 0.],
        [4., 0.],
        [4., 1.],
        [1., 1.],
        [1., 4.],
        [0., 4.],
    ])];
    let b = [rect(0.5, 0.5, 2., 2.)];
    area(&run(&a, &b, BooleanOp::Intersection), 1.75);
    area(&run(&a, &b, BooleanOp::Union), 9.25);
}
#[test]
fn shared_edges_points_and_empty_results() {
    let a = [rect(0., 0., 1., 1.)];
    for b in [[rect(1., 0., 1., 1.)], [rect(1., 1., 1., 1.)]] {
        area(&run(&a, &b, BooleanOp::Union), 2.);
        assert!(run(&a, &b, BooleanOp::Intersection).regions.is_empty());
    }
    let touching = run(&a, &[rect(1., 1., 1., 1.)], BooleanOp::Union);
    assert_eq!(touching.regions.len(), 2);
    assert!(run(&a, &a, BooleanOp::Difference).regions.is_empty());
    assert!(
        run(&a, &a, BooleanOp::SymmetricDifference)
            .regions
            .is_empty()
    );
}
#[test]
fn self_intersection_and_fill_rules() {
    let bow = ring(&[[0., 0.], [2., 2.], [0., 2.], [2., 0.]]);
    let output = normalize_polygons(&[bow], PolygonOptions::default()).unwrap();
    area(&output, 2.);
    assert_eq!(output.regions.len(), 2);
    let r = rect(0., 0., 2., 2.);
    assert!(
        normalize_polygons(&[r.clone(), r.clone()], PolygonOptions::default())
            .unwrap()
            .regions
            .is_empty()
    );
    let options = PolygonOptions {
        subject_fill: PolygonFillRule::NonZero,
        ..Default::default()
    };
    area(&normalize_polygons(&[r.clone(), r], options).unwrap(), 4.);
}
#[test]
fn signed_zero_repeated_points_and_degenerate_input() {
    let r = ring(&[[-0., 0.], [2., 0.], [2., 0.], [2., 2.], [0., 2.], [-0., 0.]]);
    area(
        &normalize_polygons(&[r], PolygonOptions::default()).unwrap(),
        4.,
    );
    for r in [
        ring(&[]),
        ring(&[[1., 1.]]),
        ring(&[[0., 0.], [2., 0.], [1., 0.]]),
    ] {
        assert!(
            normalize_polygons(&[r], PolygonOptions::default())
                .unwrap()
                .regions
                .is_empty()
        );
    }
}
#[test]
fn small_scale_and_large_translation_stay_f64() {
    let a = [rect(1e12, 1e12, 2., 2.)];
    let b = [rect(1e12 + 0.5, 1e12 + 0.5, 2., 2.)];
    area(&run(&a, &b, BooleanOp::Intersection), 2.25);
    let a = [rect(0., 0., 2e-6, 2e-6)];
    let b = [rect(1e-6, 1e-6, 2e-6, 2e-6)];
    let options = PolygonOptions {
        tolerance_m: 1e-14,
        ..Default::default()
    };
    let output = polygon_boolean(&a, &b, BooleanOp::Intersection, options).unwrap();
    assert!((output.area_m2().unwrap() / 1e-12 - 1.).abs() < 1e-12);
}
#[test]
fn input_errors_budget_and_cancel_are_atomic() {
    let a = [rect(0., 0., 2., 2.)];
    let before = a.clone();
    for options in [
        PolygonOptions {
            max_work: 1,
            ..Default::default()
        },
        PolygonOptions {
            max_intermediate_records: 3,
            ..Default::default()
        },
    ] {
        assert_eq!(
            polygon_boolean(&a, &a, BooleanOp::Union, options),
            Err(PolygonError::BudgetExceeded)
        );
    }
    assert_eq!(
        polygon_boolean_with(&a, &a, BooleanOp::Union, Default::default(), |_| false),
        Err(PolygonError::Cancelled)
    );
    assert_eq!(a, before);
    let invalid = ring(&[[0., 0.], [1., 0.], [f64::NAN, 1.]]);
    assert_eq!(
        normalize_polygons(&[invalid], Default::default()),
        Err(PolygonError::InvalidInput)
    );
    assert_eq!(
        normalize_polygons(
            &a,
            PolygonOptions {
                tolerance_m: 0.,
                ..Default::default()
            }
        ),
        Err(PolygonError::InvalidInput)
    );
}

#[test]
fn input_vertices_and_intermediate_records_have_separate_budget_meanings() {
    let input = [rect(0., 0., 2., 2.)];
    area(
        &normalize_polygons(
            &input,
            PolygonOptions {
                max_input_vertices: 4,
                max_intermediate_records: 100,
                ..Default::default()
            },
        )
        .unwrap(),
        4.,
    );
    assert_eq!(
        normalize_polygons(
            &input,
            PolygonOptions {
                max_input_vertices: 3,
                ..Default::default()
            }
        ),
        Err(PolygonError::BudgetExceeded)
    );
    assert_eq!(
        normalize_polygons(
            &input,
            PolygonOptions {
                max_intermediate_records: 3,
                ..Default::default()
            }
        ),
        Err(PolygonError::BudgetExceeded)
    );
}

#[test]
fn all_four_standard_winding_fill_rules_use_the_same_signed_count() {
    let clockwise = rect(0., 0., 3., 3.).reverse();
    area(
        &normalize_polygons(
            core::slice::from_ref(&clockwise),
            PolygonOptions {
                subject_fill: PolygonFillRule::Negative,
                ..Default::default()
            },
        )
        .unwrap(),
        9.,
    );
    assert!(
        normalize_polygons(
            &[clockwise],
            PolygonOptions {
                subject_fill: PolygonFillRule::Positive,
                ..Default::default()
            }
        )
        .unwrap()
        .regions
        .is_empty()
    );
}
#[test]
fn seeded_rectangles_against_analytic_area_oracle() {
    let mut seed = 0x61c88647u64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 32) as u32) as f64 / u32::MAX as f64
    };
    for case in 0..128 {
        let [x, y, u, v] = core::array::from_fn::<_, 4, _>(|_| random() * 8. - 4.);
        let [w, h, q, r] = core::array::from_fn::<_, 4, _>(|_| random() * 3. + 0.01);
        let a = [rect(x, y, w, h)];
        let b = [rect(u, v, q, r)];
        let intersection =
            ((x + w).min(u + q) - x.max(u)).max(0.) * ((y + h).min(v + r) - y.max(v)).max(0.);
        for (op, expected) in [
            (BooleanOp::Union, w * h + q * r - intersection),
            (BooleanOp::Intersection, intersection),
            (BooleanOp::Difference, w * h - intersection),
            (
                BooleanOp::SymmetricDifference,
                w * h + q * r - 2. * intersection,
            ),
        ] {
            let output = polygon_boolean(&a, &b, op, Default::default())
                .unwrap_or_else(|e| panic!("case {case} {op:?}: {e:?}, {a:?}, {b:?}"));
            area(&output, expected);
        }
    }
}
