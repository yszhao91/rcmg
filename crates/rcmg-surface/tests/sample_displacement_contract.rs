//! 原Algo点网格位移迁移：形状、数值、资源和作者所有权合同。
use rcmg_core::XYZ;
use rcmg_surface::{SampleDisplacementError as Error, displace_sample_rows};

#[test]
fn test_offset_surface() {
    let points = vec![
        vec![XYZ::new(0.0_f32, 0., 0.), XYZ::new(1., 0., 0.)],
        vec![XYZ::new(0., 1., 0.), XYZ::new(1., 1., 0.)],
    ];
    let normals = vec![vec![XYZ::Z; 2]; 2];
    // 原normal*distance合法效果保留；显式投影到Owner的m制位移场。
    let deltas: Vec<Vec<_>> = normals
        .iter()
        .map(|r| r.iter().map(|n| *n * 0.5).collect())
        .collect();
    let before = points.clone();
    let result = displace_sample_rows(&points, &deltas, 6, |_| true).unwrap();
    assert_eq!(result.iter().map(Vec::len).collect::<Vec<_>>(), vec![2, 2]);
    for (r, row) in result.iter().enumerate() {
        for (c, p) in row.iter().enumerate() {
            assert_eq!(*p, XYZ::new(points[r][c].x, points[r][c].y, 0.5));
        }
    }
    assert_eq!(points, before);
}
#[test]
fn test_offset_surface_empty() {
    assert!(
        displace_sample_rows::<f64>(&[], &[], 0, |_| true)
            .unwrap()
            .is_empty()
    );
    let empty_row: Vec<Vec<XYZ<f64>>> = vec![vec![]];
    assert_eq!(
        displace_sample_rows(&empty_row, &empty_row, 1, |_| true).unwrap(),
        empty_row
    );
    assert_eq!(
        displace_sample_rows(&empty_row, &empty_row, 0, |_| true).unwrap_err(),
        Error::RecordBudget
    );
}
#[test]
fn test_offset_surface_clone() {
    // 原重复DTO克隆检查迁为返回点行所有权：可编辑输出，不修改源或另一份输出。
    let points = vec![vec![XYZ::new(1.0_f64, 2., 3.)]];
    let delta = vec![vec![XYZ::Z * 0.5]];
    let result = displace_sample_rows(&points, &delta, 2, |_| true).unwrap();
    let mut other = result.clone();
    other[0][0].z = 99.;
    assert_eq!(points[0][0], XYZ::new(1., 2., 3.));
    assert_eq!(result[0][0], XYZ::new(1., 2., 3.5));
}
#[test]
fn mismatched_rows_or_columns_are_rejected_instead_of_zip_truncation() {
    let points = vec![vec![XYZ::<f64>::ZERO, XYZ::X]];
    assert_eq!(
        displace_sample_rows(&points, &[], 100, |_| true).unwrap_err(),
        Error::ShapeMismatch { row: None }
    );
    let one = vec![vec![XYZ::Z]];
    assert_eq!(
        displace_sample_rows(&points, &one, 100, |_| true).unwrap_err(),
        Error::ShapeMismatch { row: Some(0) }
    );
    assert_eq!(points[0].len(), 2);
}
#[test]
fn invalid_samples_are_not_accepted_as_points() {
    let points = vec![vec![XYZ::<f64>::ZERO]];
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let field = vec![vec![XYZ::new(0., 0., invalid)]];
        assert_eq!(
            displace_sample_rows(&points, &field, 2, |_| true).unwrap_err(),
            Error::InvalidSample { row: 0, column: 0 }
        );
        assert_eq!(field[0][0].z.to_bits(), invalid.to_bits());
    }
    let invalid = vec![vec![XYZ::new(f64::NAN, 0., 0.)]];
    assert_eq!(
        displace_sample_rows(&invalid, &points, 2, |_| true).unwrap_err(),
        Error::InvalidSample { row: 0, column: 0 }
    );
}
#[test]
fn overflow_lost_displacement_and_signed_zero_have_explicit_contracts() {
    let source = vec![vec![XYZ::new(-0.0_f64, 1e20, 0.)]];
    let zero = vec![vec![XYZ::ZERO]];
    let identity = displace_sample_rows(&source, &zero, 2, |_| true).unwrap();
    assert_eq!(identity[0][0].x.to_bits(), (-0.0_f64).to_bits());
    assert_eq!(identity[0][0].y.to_bits(), source[0][0].y.to_bits());
    let tiny = vec![vec![XYZ::Y]];
    assert_eq!(
        displace_sample_rows(&source, &tiny, 2, |_| true).unwrap_err(),
        Error::NumericResolution { row: 0, column: 0 }
    );
    let huge = vec![vec![XYZ::new(f64::MAX, 0., 0.)]];
    assert_eq!(
        displace_sample_rows(&huge, &huge, 2, |_| true).unwrap_err(),
        Error::NumericRange { row: 0, column: 0 }
    );
}
#[test]
fn cumulative_row_and_point_budget_and_cancel_do_not_publish_partial_success() {
    let points = vec![
        vec![XYZ::<f64>::ZERO, XYZ::X],
        vec![XYZ::Y, XYZ::X + XYZ::Y],
    ];
    let fields = vec![vec![XYZ::Z * 0.1; 2]; 2];
    let before = points.clone();
    assert_eq!(
        displace_sample_rows(&points, &fields, 5, |_| true).unwrap_err(),
        Error::RecordBudget
    );
    let mut progress = Vec::new();
    assert_eq!(
        displace_sample_rows(&points, &fields, 6, |n| {
            progress.push(n);
            n < 3
        })
        .unwrap_err(),
        Error::Cancelled
    );
    assert_eq!(progress, vec![0, 1, 2, 3]);
    assert_eq!(points, before);
    assert_eq!(
        displace_sample_rows(&points, &fields, 6, |_| true)
            .unwrap()
            .len(),
        2
    );
}
#[test]
fn f32_and_f64_keep_native_scale_without_narrowing() {
    for scale in [1e-30_f32, 1., 1e30] {
        let point = vec![vec![XYZ::new(3. * scale, 4. * scale, 0.)]];
        let delta = vec![vec![XYZ::Z * scale]];
        let r = displace_sample_rows(&point, &delta, 2, |_| true).unwrap();
        assert_eq!(r[0][0], XYZ::new(3. * scale, 4. * scale, scale));
    }
    for scale in [f64::from_bits(1), 1e-200_f64, 1., 1e200] {
        let point = vec![vec![XYZ::new(3. * scale, 4. * scale, 0.)]];
        let delta = vec![vec![XYZ::Z * scale]];
        let r = displace_sample_rows(&point, &delta, 2, |_| true).unwrap();
        assert_eq!(r[0][0], XYZ::new(3. * scale, 4. * scale, scale));
    }
}
