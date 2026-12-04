//! 解析折线、跨精度和数值范围验证；不依赖路径内部存储或宿主铁路实现。
use rcmg_core::XYZ;
use rcmg_curve::{
    PolylinePath, PolylinePathError as Error, PolylinePathLimits, PolylineVertexSide,
    resample_closed_section,
};

#[test]
fn borrowed_owned_and_corner_contracts_share_one_kernel() {
    let points = vec![
        XYZ::new(0_f64, 0., 0.),
        XYZ::new(3., 0., 0.),
        XYZ::new(3., 4., 0.),
    ];
    let address = points.as_ptr();
    let borrowed = PolylinePath::borrowed(&points, 0., PolylinePathLimits::default()).unwrap();
    assert_eq!(borrowed.points_m().as_ptr(), address);
    let incoming = borrowed
        .sample_with_side(3., PolylineVertexSide::Incoming)
        .unwrap();
    let outgoing = borrowed.sample(3.).unwrap();
    assert_eq!(incoming.position_m, outgoing.position_m);
    assert_eq!(incoming.tangent, XYZ::new(1., 0., 0.));
    assert_eq!(outgoing.tangent, XYZ::new(0., 1., 0.));
    assert_eq!(incoming.segment_parameter, 1.);
    let owned = PolylinePath::from_owned(points, 0., PolylinePathLimits::default()).unwrap();
    assert_eq!(owned.points_m().as_ptr(), address);
    assert_eq!(owned.sample(5.).unwrap().position_m, XYZ::new(3., 2., 0.));
}

#[test]
fn closed_section_keeps_seam_count_and_double_precision() {
    let base = 1e12_f64;
    let square = [
        XYZ::new(base, 0., 0.),
        XYZ::new(base + 2., 0., 0.),
        XYZ::new(base + 2., 2., 0.),
        XYZ::new(base, 2., 0.),
    ];
    let result = resample_closed_section(&square, 8, 1e-10).unwrap();
    let expected = [
        (0., 0.),
        (1., 0.),
        (2., 0.),
        (2., 1.),
        (2., 2.),
        (1., 2.),
        (0., 2.),
        (0., 1.),
    ];
    assert_eq!(result.len(), expected.len());
    for (point, (x, y)) in result.iter().zip(expected) {
        assert_eq!(*point, XYZ::new(base + x, y, 0.));
    }
}

fn path() -> PolylinePath<'static> {
    PolylinePath::new(
        &[
            XYZ::new(0., 0., 0.),
            XYZ::new(3., 0., 0.),
            XYZ::new(3., 4., 0.),
        ],
        0.,
        PolylinePathLimits::default(),
    )
    .unwrap()
}

#[test]
fn analytic_station_and_corner_provenance() {
    let path = path();
    assert_eq!(path.stations_m(), &[0., 3., 7.]);
    assert_eq!(path.total_length_m(), 7.);
    let corner = path.sample(3.).unwrap();
    assert_eq!(corner.position_m, XYZ::new(3., 0., 0.));
    assert_eq!(corner.tangent, XYZ::new(0., 1., 0.));
    assert_eq!((corner.segment_index, corner.segment_parameter), (1, 0.));
    let middle = path.sample(5.).unwrap();
    assert_eq!(middle.position_m, XYZ::new(3., 2., 0.));
    assert_eq!(middle.segment_parameter, 0.5);
    assert_eq!(path.sample(0.).unwrap().position_m, path.points_m()[0]);
    assert_eq!(path.sample(7.).unwrap().position_m, path.points_m()[2]);
    assert_eq!(path.sample(7.).unwrap().segment_parameter, 1.);
}

#[test]
fn clipping_retains_bends_and_original_stations() {
    let path = path();
    let samples = path.slice(2., 5.).unwrap();
    assert_eq!(
        samples.iter().map(|s| s.position_m).collect::<Vec<_>>(),
        vec![
            XYZ::new(2., 0., 0.),
            XYZ::new(3., 0., 0.),
            XYZ::new(3., 2., 0.)
        ]
    );
    assert_eq!(
        samples.iter().map(|s| s.distance_m).collect::<Vec<_>>(),
        vec![2., 3., 5.]
    );
    assert_eq!(path.slice(3., 3.).unwrap().len(), 1);
    assert_eq!(path.slice(3., 4.).unwrap().len(), 2);
    assert_eq!(path.slice(0., 7.).unwrap().len(), 3);
    assert_eq!(path.slice(4., 3.), Err(Error::InvalidSamplingRange));
}

#[test]
fn uniform_arc_sampling_has_explicit_spacing_and_output_budgets() {
    let path = path();
    let samples = path.resample(7).unwrap();
    assert_eq!(samples.len(), 8);
    for (index, sample) in samples.iter().enumerate() {
        assert_eq!(sample.distance_m, index as f64);
    }
    assert_eq!(path.resample_by_max_spacing(2.).unwrap().len(), 5);
    assert_eq!(path.resample_by_max_spacing(20.).unwrap().len(), 2);
    let limited = PolylinePath::new(
        path.points_m(),
        0.,
        PolylinePathLimits {
            max_points: 3,
            max_output_samples: 2,
        },
    )
    .unwrap();
    assert!(matches!(
        limited.slice(0., 7.),
        Err(Error::OutputLimitExceeded {
            requested: 3,
            maximum: 2
        })
    ));
    assert!(matches!(
        limited.resample(2),
        Err(Error::OutputLimitExceeded { .. })
    ));
    assert!(matches!(
        limited.resample_by_max_spacing(1.),
        Err(Error::OutputLimitExceeded { .. })
    ));
    assert_eq!(path.resample(0), Err(Error::InvalidSamplingRange));
    assert_eq!(
        path.resample_by_max_spacing(0.),
        Err(Error::InvalidSamplingRange)
    );
}

#[test]
fn same_kernel_supports_xyz_f32_and_xyz_f64_without_narrowing() {
    let single = PolylinePath::new(
        &[XYZ::new(0_f32, 0., 0.), XYZ::new(3., 4., 0.)],
        0.,
        PolylinePathLimits::default(),
    )
    .unwrap();
    assert_eq!(single.total_length_m(), 5_f32);
    assert_eq!(
        single.sample(2.5).unwrap().position_m,
        XYZ::new(1.5, 2., 0.)
    );
    assert_eq!(single.resample(2).unwrap().len(), 3);
    assert_eq!(single.resample_by_max_spacing(2.5).unwrap().len(), 3);
    let base = 1e12_f64;
    let mut source = vec![XYZ::new(base, 0., 0.), XYZ::new(base + 1., 0., 0.)];
    let double = PolylinePath::new(&source, 0., PolylinePathLimits::default()).unwrap();
    source[1].x = base + 2.;
    assert_eq!(double.sample(0.25).unwrap().position_m.x, base + 0.25);
    assert_eq!(double.total_length_m(), 1.);
}

#[test]
fn scaled_norm_keeps_representable_extremes() {
    for scale in [1e-200_f64, 1e200] {
        let path = PolylinePath::new(
            &[XYZ::ZERO, XYZ::new(3. * scale, 4. * scale, 0.)],
            0.,
            PolylinePathLimits::default(),
        )
        .unwrap();
        assert!((path.total_length_m() / (5. * scale) - 1.).abs() < 1e-14);
        let sample = path.sample(path.total_length_m() / 2.).unwrap();
        assert!((sample.tangent.x - 0.6).abs() < 1e-14);
        assert!((sample.position_m.y / (2. * scale) - 1.).abs() < 1e-14);
    }
}

#[test]
fn invalid_and_unrepresentable_inputs_are_distinct_failures() {
    let limits = PolylinePathLimits::default();
    assert_eq!(
        PolylinePath::new(&[], 0., limits),
        Err(Error::InsufficientPoints)
    );
    assert_eq!(
        PolylinePath::new(&[XYZ::ZERO, XYZ::ZERO], 0., limits),
        Err(Error::DegenerateSegment { index: 0 })
    );
    assert_eq!(
        PolylinePath::new(&[XYZ::ZERO, XYZ::new(f64::NAN, 0., 0.)], 0., limits),
        Err(Error::NonFinitePoint { index: 1 })
    );
    assert_eq!(
        PolylinePath::new(
            &[XYZ::ZERO, XYZ::new(1e16, 0., 0.), XYZ::new(1e16, 1., 0.)],
            0.,
            limits
        ),
        Err(Error::UnrepresentableLength { index: 1 })
    );
    for distance in [-1., 8., f64::NAN, f64::INFINITY] {
        assert_eq!(path().sample(distance), Err(Error::InvalidDistance));
    }
    // 最小正f32仍是合法源段，但它的一半会舍入到零，必须标记输出样本错误。
    let tiny = PolylinePath::new(
        &[XYZ::ZERO, XYZ::new(f32::from_bits(1), 0., 0.)],
        0.,
        limits,
    )
    .unwrap();
    assert_eq!(
        tiny.resample(2),
        Err(Error::UnrepresentableSampling { sample_index: 1 })
    );
}

#[test]
fn maximum_spacing_checks_actual_rounded_distances_in_both_precisions() {
    let single = PolylinePath::new(
        &[XYZ::ZERO, XYZ::new(1_f32, 0., 0.)],
        0.,
        PolylinePathLimits::default(),
    )
    .unwrap();
    let double = PolylinePath::new(
        &[XYZ::ZERO, XYZ::new(1_f64, 0., 0.)],
        0.,
        PolylinePathLimits::default(),
    )
    .unwrap();
    let a = single.resample_by_max_spacing(0.1).unwrap();
    let b = double.resample_by_max_spacing(0.1).unwrap();
    assert!(
        a.windows(2)
            .all(|p| p[1].distance_m - p[0].distance_m <= 0.1)
    );
    assert!(
        b.windows(2)
            .all(|p| p[1].distance_m - p[0].distance_m <= 0.1)
    );
    assert_eq!(a.last().unwrap().distance_m, 1.);
    assert_eq!(b.last().unwrap().distance_m, 1.);
}
