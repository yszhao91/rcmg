//! 对照轴线解析式和独立穷举，不用同一叶核充当数值oracle。
use rcmg_geometry::{Point2, Segment2};
use rcmg_spatial::ports_2d::NearestSegmentDistance2D;
use rcmg_spatial::{SegmentIndex2, SegmentIndexError, SegmentIndexOptions};

#[test]
fn huge_translations_keep_finite_answers_and_never_hide_visited_range_failures() {
    // 绝对坐标的平方不可表示，仍允许原有限相对查询；不能把证书当成输入门槛。
    let origin = 1e200_f64;
    let index = SegmentIndex2::new(
        vec![segment([origin, 0.], [origin, 0.])],
        Default::default(),
    )
    .unwrap();
    assert_eq!(
        index.nearest_distance_squared(Point2::new(origin, 0.)),
        Ok(Some(0.))
    );
    assert_eq!(
        index.nearest_distance_squared(Point2::new(0., 0.)),
        Err(SegmentIndexError::NumericRange)
    );
    let mixed = SegmentIndex2::new(
        vec![
            segment([0., 0.], [0., 0.]),
            segment([origin, 0.], [origin, 0.]),
        ],
        SegmentIndexOptions {
            leaf_capacity: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        mixed.nearest_distance_squared(Point2::new(0., 0.)),
        Err(SegmentIndexError::NumericRange),
        "实际访问的远子盒范围失败不能因近侧零距离被吞掉"
    );
    // 常规有证书路径保留精确端点，并允许大但可表示的f32平方距离。
    let large = SegmentIndex2::new(
        vec![segment([-1e18_f32, 0.], [1e18, 0.])],
        Default::default(),
    )
    .unwrap();
    assert_eq!(
        large.nearest_distance_squared(Point2::new(1e18, 0.)),
        Ok(Some(0.))
    );
}

fn segment<T>(a: [T; 2], b: [T; 2]) -> Segment2<T>
where
    T: rcmg_core::Scalar,
{
    let [x, y] = a;
    let [u, v] = b;
    Segment2::new(Point2::new(x, y), Point2::new(u, v))
}

#[test]
fn f32_boundary_distance_matches_analytic_rectangle_for_all_leaf_sizes() {
    let segments = vec![
        segment([0., 0.], [4., 0.]),
        segment([4., 0.], [4., 3.]),
        segment([4., 3.], [0., 3.]),
        segment([0., 3.], [0., 0.]),
    ];
    for leaf_capacity in [1, 2, 8] {
        let index = SegmentIndex2::<f32>::new(
            segments.clone(),
            SegmentIndexOptions {
                leaf_capacity,
                ..Default::default()
            },
        )
        .unwrap();
        for x in -8..=24 {
            for y in -8..=20 {
                let (x, y) = (x as f32 * 0.25, y as f32 * 0.25);
                let outside_x = if x < 0. { -x } else { (x - 4.).max(0.) };
                let outside_y = if y < 0. { -y } else { (y - 3.).max(0.) };
                let expected = if outside_x > 0. || outside_y > 0. {
                    outside_x * outside_x + outside_y * outside_y
                } else {
                    x.min(4. - x).min(y.min(3. - y)).powi(2)
                };
                assert_eq!(
                    index.nearest_distance_squared(Point2::new(x, y)).unwrap(),
                    Some(expected)
                );
            }
        }
    }
}

#[test]
fn f64_survey_clearance_keeps_sub_f32_detail_and_matches_axis_line_oracle() {
    let origin = 1e8_f64;
    let segments = (0..31)
        .map(|i| {
            segment(
                [origin + i as f64 * 0.001, 0.],
                [origin + i as f64 * 0.001, 2.],
            )
        })
        .collect();
    let index = SegmentIndex2::new(
        segments,
        SegmentIndexOptions {
            leaf_capacity: 3,
            ..Default::default()
        },
    )
    .unwrap();
    for i in 0..200 {
        let x = origin + (i as f64) * 0.000173;
        let y = -0.5 + (i as f64) * 0.017;
        let dy = if y < 0. { -y } else { (y - 2.).max(0.) };
        let expected = (0..31)
            .map(|j| (x - (origin + j as f64 * 0.001)).powi(2) + dy * dy)
            .fold(f64::INFINITY, f64::min);
        let actual = index
            .nearest_distance_squared(Point2::new(x, y))
            .unwrap()
            .unwrap();
        assert!(
            (actual - expected).abs() <= expected.abs() * 1e-12 + 1e-20,
            "{actual} vs {expected}"
        );
    }
    assert!(
        index
            .nearest_distance_squared(Point2::new(origin + 0.0001, 1.))
            .unwrap()
            .unwrap()
            > 0.
    );
}

#[test]
fn f64_range_is_not_narrowed_to_f32_and_geometry_is_immutable() {
    let index = SegmentIndex2::new(
        vec![segment([1e40_f64, 0.], [2e40, 0.])],
        Default::default(),
    )
    .unwrap();
    let distance = index
        .nearest_distance_squared(Point2::new(1.5e40, 3e39))
        .unwrap()
        .unwrap();
    assert!((distance / 9e78 - 1.).abs() < 1e-14);
    assert_eq!(index.len(), 1);
}

#[test]
fn short_segment_policy_is_explicit_and_empty_is_distinct_from_invalid() {
    let s = vec![segment([0_f32, 0.], [0.0001, 0.])];
    let normal = SegmentIndex2::new(s.clone(), Default::default()).unwrap();
    let legacy = SegmentIndex2::new(
        s,
        SegmentIndexOptions {
            degenerate_length_squared: f32::EPSILON,
            ..Default::default()
        },
    )
    .unwrap();
    let p = Point2::new(0.0001, 0.);
    assert_eq!(normal.nearest_distance_squared(p).unwrap(), Some(0.));
    assert_eq!(
        legacy.nearest_distance_squared(p).unwrap(),
        Some(0.0001_f32.powi(2))
    );
    let empty = SegmentIndex2::<f64>::new(vec![], Default::default()).unwrap();
    assert!(empty.is_empty());
    assert_eq!(
        empty.nearest_distance_squared(Point2::new(0., 0.)).unwrap(),
        None
    );
    assert_eq!(
        empty.nearest_distance_squared(Point2::new(f64::NAN, 0.)),
        Err(SegmentIndexError::NonFiniteQuery)
    );
}

#[test]
fn numeric_failures_and_invalid_construction_are_not_misses() {
    assert!(matches!(
        SegmentIndex2::new(
            vec![segment([0_f32, 0.], [f32::NAN, 0.])],
            Default::default()
        ),
        Err(SegmentIndexError::NonFiniteSegment(0))
    ));
    assert!(matches!(
        SegmentIndex2::<f32>::new(
            vec![],
            SegmentIndexOptions {
                leaf_capacity: 0,
                ..Default::default()
            }
        ),
        Err(SegmentIndexError::InvalidLeafCapacity)
    ));
    assert!(matches!(
        SegmentIndex2::<f64>::new(
            vec![],
            SegmentIndexOptions {
                degenerate_length_squared: -1.,
                ..Default::default()
            }
        ),
        Err(SegmentIndexError::InvalidDegeneracyThreshold)
    ));
    let index = SegmentIndex2::new(
        vec![segment([-1e30_f32, 0.], [1e30, 0.])],
        Default::default(),
    )
    .unwrap();
    assert_eq!(
        index.nearest_distance_squared(Point2::new(0., 1.)),
        Err(SegmentIndexError::NumericRange)
    );
}

#[test]
fn endpoint_cancellation_uses_original_endpoint_not_reconstructed_point() {
    let index =
        SegmentIndex2::new(vec![segment([-1e8_f32, 0.], [1., 0.])], Default::default()).unwrap();
    assert_eq!(
        index.nearest_distance_squared(Point2::new(1., 0.)).unwrap(),
        Some(0.)
    );
}
