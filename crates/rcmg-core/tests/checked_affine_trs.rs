//! 独立 f64 Rodrigues/四元数向量公式校验矩阵等价，不调用生产 TRS 构造作 oracle。

use rcmg_core::{Mat4, TrsDecompositionError as Error, XYZW};

fn matrix64(columns: [[f64; 4]; 4]) -> Mat4<f64> {
    let column = |v: [f64; 4]| XYZW::new(v[0], v[1], v[2], v[3]);
    Mat4::from_cols(
        column(columns[0]),
        column(columns[1]),
        column(columns[2]),
        column(columns[3]),
    )
}

fn matrix32(columns: [[f64; 4]; 4]) -> Mat4<f32> {
    let column = |v: [f64; 4]| XYZW::new(v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32);
    Mat4::from_cols(
        column(columns[0]),
        column(columns[1]),
        column(columns[2]),
        column(columns[3]),
    )
}

fn cross(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

fn sample_columns(scales: [f64; 3], angle: f64) -> [[f64; 4]; 4] {
    let axis = [2.0, -3.0, 5.0].map(|v| v / 38.0_f64.sqrt());
    let (sine, cosine) = angle.sin_cos();
    let mut columns = [[0.0; 4]; 4];
    for column in 0..3 {
        let basis = core::array::from_fn(|row| if row == column { 1.0 } else { 0.0 });
        let tangent = cross(axis, basis);
        for row in 0..3 {
            columns[column][row] = scales[column]
                * (cosine * basis[row]
                    + (1.0 - cosine) * axis[row] * axis[column]
                    + sine * tangent[row]);
        }
    }
    columns[3] = [10.0, -23.0, 47.0, 1.0];
    columns
}

fn assert_reconstruction(
    columns: [[f64; 4]; 4],
    scale: [f64; 3],
    quaternion: [f64; 4],
    translation: [f64; 3],
    tolerance: f64,
) {
    let norm: f64 = quaternion.into_iter().map(|v| v * v).sum();
    assert!((norm - 1.0).abs() <= tolerance, "非单位四元数：{norm}");
    assert_eq!(translation, [columns[3][0], columns[3][1], columns[3][2]]);
    let vector = [quaternion[0], quaternion[1], quaternion[2]];
    // 用 qvq⁻¹ 的两次叉积形式重构各基向量，独立于生产矩阵展开式。
    for column in 0..3 {
        let basis = core::array::from_fn(|row| if row == column { 1.0 } else { 0.0 });
        let first = cross(vector, basis);
        let second = cross(vector, first);
        let maximum = columns[column][..3]
            .iter()
            .fold(0.0_f64, |m, v| m.max(v.abs()));
        for row in 0..3 {
            let actual =
                (basis[row] + 2.0 * quaternion[3] * first[row] + 2.0 * second[row]) * scale[column];
            assert!(actual.is_finite());
            let error = (actual / maximum - columns[column][row] / maximum).abs();
            assert!(
                error <= tolerance,
                "列{column}行{row}误差{error}，scale={scale:?}"
            );
        }
    }
}

fn check64(columns: [[f64; 4]; 4]) {
    let matrix = matrix64(columns);
    let before = matrix;
    let (scale, rotation, translation) = matrix.try_to_scale_rotation_translation(1e-12).unwrap();
    assert_eq!(matrix, before, "分解必须只读输入");
    assert_reconstruction(
        columns,
        [scale.x, scale.y, scale.z],
        rotation.to_xyzw().to_array(),
        [translation.x, translation.y, translation.z],
        2e-12,
    );
}

fn check32(columns: [[f64; 4]; 4]) {
    let matrix = matrix32(columns);
    let (scale, rotation, translation) = matrix.try_to_scale_rotation_translation(1e-5).unwrap();
    let rounded = [matrix.x_axis, matrix.y_axis, matrix.z_axis, matrix.w_axis]
        .map(|column| column.to_array().map(f64::from));
    assert_reconstruction(
        rounded,
        [scale.x, scale.y, scale.z].map(f64::from),
        rotation.to_xyzw().to_array().map(f64::from),
        [translation.x, translation.y, translation.z].map(f64::from),
        2e-5,
    );
}

#[test]
fn all_reflections_and_nonuniform_scales_reconstruct_in_both_precisions() {
    for signs in 0..8 {
        let scales = core::array::from_fn(|axis| {
            [2.0, 5.0, 11.0][axis] * if signs & (1 << axis) == 0 { 1.0 } else { -1.0 }
        });
        for angle in [0.0, 0.001, 0.7, 1.57, 2.41, core::f64::consts::PI, -2.8] {
            let columns = sample_columns(scales, angle);
            check32(columns);
            check64(columns);
            let (scale, _, _) = matrix64(columns)
                .try_to_scale_rotation_translation(1e-12)
                .unwrap();
            assert!(scale.y > 0.0 && scale.z > 0.0);
            assert_eq!(
                scale.x.is_sign_negative(),
                scales.iter().filter(|s| **s < 0.0).count() % 2 == 1
            );
        }
    }
}

#[test]
fn extreme_finite_scales_do_not_overflow_or_underflow_squared_lengths() {
    check32(sample_columns([1e30, 1e-30, -17.0], 0.7));
    check64(sample_columns([1e300, 1e-300, -17.0], 0.7));
    let mut columns = sample_columns([1.0; 3], 0.0);
    columns[0][0] = f64::from(f32::from_bits(1));
    columns[1][1] = f64::from(f32::MAX);
    columns[3][0] = f64::from(f32::MAX);
    check32(columns);
    columns[0][0] = f64::from_bits(1);
    columns[1][1] = f64::MAX;
    columns[3][0] = -f64::MAX;
    check64(columns);
}

#[test]
fn invalid_tolerance_is_typed_and_zero_tolerance_accepts_exact_identity() {
    for tolerance in [-1.0, 1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            Mat4::<f64>::IDENTITY.try_to_scale_rotation_translation(tolerance),
            Err(Error::InvalidTolerance)
        );
        assert_eq!(
            Mat4::<f32>::IDENTITY.try_to_scale_rotation_translation(tolerance as f32),
            Err(Error::InvalidTolerance)
        );
    }
    assert!(
        Mat4::<f32>::IDENTITY
            .try_to_scale_rotation_translation(0.0)
            .is_ok()
    );
}

#[test]
fn rejects_every_nonfinite_matrix_entry_including_translation() {
    for column in 0..4 {
        for row in 0..4 {
            for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut columns = sample_columns([1.0; 3], 0.0);
                columns[column][row] = value;
                assert_eq!(
                    matrix64(columns).try_to_scale_rotation_translation(1e-12),
                    Err(Error::NonFinite)
                );
                assert_eq!(
                    matrix32(columns).try_to_scale_rotation_translation(1e-5),
                    Err(Error::NonFinite)
                );
            }
        }
    }
}

#[test]
fn rejects_even_tiny_projective_terms_and_nonunit_homogeneous_coordinate() {
    for column in 0..4 {
        let mut columns = sample_columns([1.0; 3], 0.0);
        columns[column][3] = if column == 3 {
            1.0 + f64::EPSILON
        } else {
            f64::MIN_POSITIVE
        };
        assert_eq!(
            matrix64(columns).try_to_scale_rotation_translation(1e-12),
            Err(Error::NonAffine)
        );
        columns[column][3] = if column == 3 {
            f64::from(1.0 + f32::EPSILON)
        } else {
            f64::from(f32::MIN_POSITIVE)
        };
        assert_eq!(
            matrix32(columns).try_to_scale_rotation_translation(1e-5),
            Err(Error::NonAffine)
        );
    }
}

#[test]
fn rejects_zero_and_linearly_dependent_axes() {
    for axis in 0..3 {
        let mut columns = sample_columns([1.0; 3], 0.0);
        columns[axis] = [0.0; 4];
        assert_eq!(
            matrix64(columns).try_to_scale_rotation_translation(1e-12),
            Err(Error::Singular)
        );
    }
    let mut columns = sample_columns([1.0; 3], 0.0);
    columns[1] = columns[0];
    assert_eq!(
        matrix32(columns).try_to_scale_rotation_translation(1e-5),
        Err(Error::Singular)
    );
}

#[test]
fn rejects_parent_nonuniform_scale_composed_with_rotated_child() {
    // 独立公式 diag(2,1,1) * Rz(0.7)；组合不是无损 TRS。
    let (sine, cosine) = 0.7_f64.sin_cos();
    let columns = [
        [2.0 * cosine, sine, 0.0, 0.0],
        [-2.0 * sine, cosine, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    assert_eq!(
        matrix32(columns).try_to_scale_rotation_translation(1e-5),
        Err(Error::Shear)
    );
    assert_eq!(
        matrix64(columns).try_to_scale_rotation_translation(1e-12),
        Err(Error::Shear)
    );
}

#[test]
fn large_translation_and_other_axes_cannot_hide_shear_on_a_tiny_axis() {
    let columns = [
        [1e20, 0.0, 0.0, 0.0],
        [5e-21, 1e-20, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [1e30, -1e30, 1e30, 1.0],
    ];
    assert_eq!(
        matrix32(columns).try_to_scale_rotation_translation(1e-5),
        Err(Error::Shear)
    );
}

#[test]
fn finite_inputs_with_unrepresentable_norm_or_subnormal_trs_are_rejected() {
    let mut columns = sample_columns([1.0; 3], 0.0);
    columns[0] = [f64::from(f32::MAX), f64::from(f32::MAX), 0.0, 0.0];
    assert_eq!(
        matrix32(columns).try_to_scale_rotation_translation(1e-5),
        Err(Error::Unrepresentable)
    );
    let tiny = f64::from(f32::from_bits(1));
    columns[0] = [tiny, tiny, 0.0, 0.0];
    columns[1] = [-tiny, tiny, 0.0, 0.0];
    assert_eq!(
        matrix32(columns).try_to_scale_rotation_translation(1e-5),
        Err(Error::Unrepresentable)
    );
}
