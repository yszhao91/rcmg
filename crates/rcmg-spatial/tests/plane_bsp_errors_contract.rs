//! 原BSP入口显式错误与尺度合同；源三角仍为f32，派生树使用f64。
use rcmg_core::XYZ;
use rcmg_spatial::{
    BSPTree, BspPlane, PlaneBspBuildError, PlaneBspOptions, PlaneBspTree, PlaneRelation, Triangle,
    split_triangle,
};

fn triangle(z: f32) -> Triangle {
    Triangle::new(
        XYZ::new(0., 0., z),
        XYZ::new(1., 0., z),
        XYZ::new(0., 1., z),
    )
}

#[test]
fn invalid_primitives_do_not_disappear_into_an_empty_or_partial_tree() {
    let collinear = Triangle::new(XYZ::ZERO, XYZ::new(1., 0., 0.), XYZ::new(2., 0., 0.));
    let mut nonfinite = triangle(0.);
    nonfinite.vertices[2].z = f32::NAN;
    for invalid in [collinear, nonfinite] {
        for primitives in [vec![invalid], vec![triangle(0.), invalid]] {
            assert_eq!(
                BSPTree::from_triangles(primitives, 1e-6).unwrap_err(),
                PlaneBspBuildError::InvalidPrimitive
            );
        }
    }
    assert!(
        BSPTree::from_triangles(Vec::new(), 1e-6)
            .unwrap()
            .root
            .is_none()
    );
}

#[test]
fn invalid_options_and_queries_are_errors_even_for_an_empty_tree() {
    for tolerance in [0., -1., f32::NAN, f32::INFINITY] {
        assert_eq!(
            BSPTree::from_triangles(Vec::new(), tolerance).unwrap_err(),
            PlaneBspBuildError::InvalidOptions
        );
    }
    let tree = PlaneBspTree::<Triangle, f64>::empty(PlaneBspOptions::default()).unwrap();
    assert_eq!(
        tree.classify_point(XYZ::ZERO).unwrap(),
        PlaneRelation::Coplanar
    );
    assert_eq!(
        tree.classify_point(XYZ::new(f64::NAN, 0., 0.)).unwrap_err(),
        PlaneBspBuildError::InvalidPrimitive
    );
    assert_eq!(
        tree.classify_primitive(&Triangle::new(XYZ::ZERO, XYZ::ZERO, XYZ::ZERO))
            .unwrap_err(),
        PlaneBspBuildError::InvalidPrimitive
    );
}

#[test]
fn depth_and_node_budget_failures_survive_the_public_tree_boundary() {
    let primitives = vec![triangle(0.), triangle(1.)];
    for (max_depth, max_nodes, expected) in [
        (1, 8, PlaneBspBuildError::DepthBudgetExceeded),
        (8, 1, PlaneBspBuildError::NodeBudgetExceeded),
    ] {
        let options = PlaneBspOptions {
            tolerance: 1e-6_f64,
            max_depth,
            max_nodes,
        };
        assert_eq!(
            PlaneBspTree::try_build(primitives.clone(), options).unwrap_err(),
            expected
        );
    }
    let tree = PlaneBspTree::try_build(primitives, PlaneBspOptions::default()).unwrap();
    assert_eq!(tree.report().node_count, 2);
    assert_eq!(
        tree.classify_point(XYZ::new(0., 0., 2.)).unwrap(),
        PlaneRelation::Front
    );
}

#[test]
fn finite_f32_support_points_can_have_an_offset_larger_than_f32_max() {
    let m = f32::MAX;
    let h = m / 16.;
    let source = Triangle::new(
        XYZ::new(m, m - h, m - h),
        XYZ::new(m - h, m, m - h),
        XYZ::new(m - h, m - h, m),
    );
    let plane = source.plane().unwrap().unwrap();
    assert!(plane.distance() > f64::from(f32::MAX));
    assert!((plane.normal().length_squared() - 1.).abs() < 1e-14);
    for point in source.vertices {
        assert!(plane.distance_to_point(point).unwrap().abs() <= f64::from(h) * 1e-14);
    }
    let tree = BSPTree::from_triangles(vec![source], h * 1e-5).unwrap();
    assert_eq!(tree.collect_triangles(), vec![source]);
}

#[test]
fn coefficient_normalization_never_silently_erases_a_plane_component() {
    assert_eq!(
        BspPlane::new(XYZ::ZERO, 0.).unwrap_err(),
        PlaneBspBuildError::InvalidPrimitive
    );
    assert_eq!(
        BspPlane::new(XYZ::new(f64::MAX, f64::from_bits(1), 0.), 0.).unwrap_err(),
        PlaneBspBuildError::NumericalFailure
    );
    assert_eq!(
        BspPlane::new(XYZ::new(f64::from_bits(1), 0., 0.), f64::MAX).unwrap_err(),
        PlaneBspBuildError::NumericalFailure
    );
    let plane = BspPlane::new(XYZ::new(0., 0., 4.), 12.).unwrap();
    assert_eq!(plane.normal(), XYZ::new(0., 0., 1.));
    assert_eq!(plane.distance(), 3.);
    assert_eq!(plane.distance_to_point(XYZ::new(0., 0., 5.)).unwrap(), 2.);
}

#[test]
fn published_f32_cut_points_must_satisfy_the_requested_plane_tolerance() {
    let base = 2_f32.powi(24);
    let source = Triangle::new(
        XYZ::new(base, 0., 0.),
        XYZ::new(base + 4., 0., 0.),
        XYZ::new(base + 4., 4., 0.),
    );
    // 此量级f32相邻值间隔为2；base+0.5不能作为合法切点发布。
    let unrepresentable = BspPlane::new(XYZ::new(1., 0., 0.), f64::from(base) + 0.5).unwrap();
    assert_eq!(
        split_triangle(&source, &unrepresentable, 1e-6).unwrap_err(),
        PlaneBspBuildError::NumericalFailure
    );
    let representable = BspPlane::new(XYZ::new(1., 0., 0.), f64::from(base) + 2.).unwrap();
    let split = split_triangle(&source, &representable, 1e-6).unwrap();
    assert_eq!((split.front.len(), split.back.len()), (2, 1));
    for triangle in split.front.iter().chain(&split.back) {
        for point in triangle.vertices {
            if !source.vertices.contains(&point) {
                assert_eq!(point.x, base + 2.);
                assert_eq!(representable.distance_to_point(point).unwrap(), 0.);
            }
        }
    }
}
