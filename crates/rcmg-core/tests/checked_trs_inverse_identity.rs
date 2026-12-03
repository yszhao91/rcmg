//! 位级兼容走冻结旧慢路；质量另用现独立矩阵oracle及解析平移。
#[path = "support/affine_oracle.rs"]
mod oracle;
#[path = "support/trs_inverse_slow.rs"]
mod slow;
use rcmg_core::{Mat4, TrsDecompositionError};

fn bits32(matrix: Mat4<f32>) -> [[u32; 4]; 4] {
    [matrix.x_axis, matrix.y_axis, matrix.z_axis, matrix.w_axis]
        .map(|column| column.to_array().map(f32::to_bits))
}
fn bits64(matrix: Mat4<f64>) -> [[u64; 4]; 4] {
    [matrix.x_axis, matrix.y_axis, matrix.z_axis, matrix.w_axis]
        .map(|column| column.to_array().map(f64::to_bits))
}
fn same32(matrix: Mat4<f32>, tolerance: f32) {
    let before = bits32(matrix);
    match (
        matrix.try_inverse_trs(tolerance),
        slow::inverse(&matrix, tolerance),
    ) {
        (Ok(actual), Ok(expected)) => assert_eq!(bits32(actual), bits32(expected)),
        (Err(actual), Err(expected)) => assert_eq!(actual, expected),
        pair => panic!("f32新旧分类不一致: {pair:?}"),
    }
    assert_eq!(bits32(matrix), before);
}
fn same64(matrix: Mat4<f64>, tolerance: f64) {
    let before = bits64(matrix);
    match (
        matrix.try_inverse_trs(tolerance),
        slow::inverse(&matrix, tolerance),
    ) {
        (Ok(actual), Ok(expected)) => assert_eq!(bits64(actual), bits64(expected)),
        (Err(actual), Err(expected)) => assert_eq!(actual, expected),
        pair => panic!("f64新旧分类不一致: {pair:?}"),
    }
    assert_eq!(bits64(matrix), before);
}
fn translated(translation: [f64; 3]) -> oracle::Matrix {
    let mut matrix = oracle::euler_matrix([0.0; 3], [1.0; 3], [0.0; 3]);
    matrix[3] = [translation[0], translation[1], translation[2], 1.0];
    matrix
}

#[test]
fn all_identity_zero_signs_keep_old_f32_and_f64_result_bits() {
    let zeros = [
        (0, 1),
        (0, 2),
        (0, 3),
        (1, 0),
        (1, 2),
        (1, 3),
        (2, 0),
        (2, 1),
        (2, 3),
        (3, 0),
        (3, 1),
        (3, 2),
    ];
    for mask in 0..(1 << zeros.len()) {
        let mut matrix = translated([0.0; 3]);
        for (bit, &(column, row)) in zeros.iter().enumerate() {
            matrix[column][row] = if mask & (1 << bit) == 0 { 0.0 } else { -0.0 };
        }
        same32(oracle::matrix32(matrix), -0.0);
        same64(oracle::matrix64(matrix), 0.0);
    }
}

#[test]
fn finite_translation_extremes_and_deterministic_bits_keep_old_results() {
    for value in [
        [0.1234567, 43.21, 0.0],
        [f32::MAX, 1.0, -f32::MAX],
        [f32::MIN_POSITIVE, f32::from_bits(1), -f32::MIN_POSITIVE],
        [1e-30, 1e30, -0.0],
        [-0.0, 0.0, -0.0],
    ] {
        same32(oracle::matrix32(translated(value.map(f64::from))), 1e-5);
    }
    for value in [
        [0.1234567, 17.31, 0.0],
        [f64::MAX, 1.0, -f64::MAX],
        [f64::MIN_POSITIVE, f64::from_bits(1), -f64::MIN_POSITIVE],
        [1e-300, 1e300, -0.0],
        [-0.0, 0.0, -0.0],
    ] {
        same64(oracle::matrix64(translated(value)), 1e-12);
    }
    for i in 1..=256_u32 {
        let x = f32::from_bits(i.wrapping_mul(0x9e37_79b9) & 0x7f7f_ffff);
        let y = f32::from_bits(i.wrapping_mul(0x85eb_ca6b) & 0x7f7f_ffff);
        same32(
            oracle::matrix32(translated([f64::from(x), -f64::from(y), 1.0])),
            1e-5,
        );
        let wide = u64::from(i).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let x = f64::from_bits(wide & 0x7fef_ffff_ffff_ffff);
        let y = f64::from_bits(wide.rotate_left(29) & 0x7fef_ffff_ffff_ffff);
        same64(oracle::matrix64(translated([x, -y, 1.0])), 1e-12);
    }
}

#[test]
fn normalized_translation_rounding_is_kept_instead_of_direct_negation() {
    let x32 = f32::from_bits(0x3dfc_d6de);
    let matrix = oracle::matrix32(translated([f64::from(x32), f64::from(43.21_f32), 0.0]));
    same32(matrix, 1e-5);
    let actual = matrix.try_inverse_trs(1e-5).unwrap().w_axis.x;
    assert_eq!(actual.to_bits(), 0xbdfc_d6df);
    assert_ne!(actual.to_bits(), (-x32).to_bits());
    let x64 = f64::from_bits(0x3fbf_9adb_b8f8_da72);
    let matrix = oracle::matrix64(translated([x64, 17.31, 0.0]));
    same64(matrix, 1e-12);
    let actual = matrix.try_inverse_trs(1e-12).unwrap().w_axis.x;
    assert_eq!(actual.to_bits(), 0xbfbf_9adb_b8f8_da73);
    assert_ne!(actual.to_bits(), (-x64).to_bits());
}

#[test]
fn invalid_tolerances_and_all_nonfinite_positions_keep_old_error_order() {
    for tolerance in [-1.0, 1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for index in 0..16 {
            let mut matrix = translated([1.0, 2.0, 4.0]);
            matrix[index / 4][index % 4] = f64::NAN;
            same32(oracle::matrix32(matrix), tolerance as f32);
            same64(oracle::matrix64(matrix), tolerance);
        }
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for index in 0..16 {
            let mut matrix = translated([1.0, 2.0, 4.0]);
            matrix[index / 4][index % 4] = value;
            same32(oracle::matrix32(matrix), 1e-5);
            same64(oracle::matrix64(matrix), 1e-12);
        }
    }
}

#[test]
fn near_identity_shear_nonaffine_and_reflection_keep_general_fallback() {
    for value in [f64::from_bits(1), 1e-8, 1e-4] {
        let mut matrix = translated([1.0, 2.0, 4.0]);
        matrix[1][0] = value;
        same32(oracle::matrix32(matrix), 1e-5);
        same64(oracle::matrix64(matrix), 1e-12);
    }
    for scale in [[-1.0, 1.0, 1.0], [2.0, 3.0, 4.0], [0.0, 1.0, 1.0]] {
        let matrix = oracle::euler_matrix([0.7, -1.1, 2.3], scale, [10.0, -23.0, 47.0]);
        same32(oracle::matrix32(matrix), 1e-5);
        same64(oracle::matrix64(matrix), 1e-12);
    }
    let mut matrix = Mat4::<f64>::IDENTITY;
    matrix.x_axis.w = f64::MIN_POSITIVE;
    same64(matrix, 1e-12);
    assert_eq!(
        matrix.try_inverse_trs(1e-12),
        Err(TrsDecompositionError::NonAffine)
    );
}

#[test]
fn analytic_exact_translation_oracle_keeps_point_and_vector_meaning() {
    for translation in [
        [1.0, 2.0, 4.0],
        [-4.0, 2.0, 1.0],
        [0.0; 3],
        [
            f64::from(f32::from_bits(1)),
            f64::from(f32::from_bits(2)),
            0.0,
        ],
    ] {
        let inverse = oracle::matrix32(translated(translation))
            .try_inverse_trs(0.0)
            .unwrap();
        assert_eq!(
            [inverse.w_axis.x, inverse.w_axis.y, inverse.w_axis.z],
            translation.map(|v| -(v as f32))
        );
    }
    for translation in [
        [1.0, 2.0, 4.0],
        [-4.0, 2.0, 1.0],
        [0.0; 3],
        [f64::from_bits(1), f64::from_bits(2), 0.0],
        [f64::MAX, 0.0, 0.0],
    ] {
        let inverse = oracle::matrix64(translated(translation))
            .try_inverse_trs(0.0)
            .unwrap();
        assert_eq!(
            [inverse.w_axis.x, inverse.w_axis.y, inverse.w_axis.z],
            translation.map(|v| -v)
        );
    }
}

#[test]
fn independent_two_sided_matrix_oracle_preserves_rotated_nonuniform_quality() {
    let identity = oracle::euler_matrix([0.0; 3], [1.0; 3], [0.0; 3]);
    for signs in 0..8 {
        let scale = core::array::from_fn(|axis| {
            [2.0, 5.0, 11.0][axis] * if signs & (1 << axis) == 0 { 1.0 } else { -1.0 }
        });
        let source = oracle::euler_matrix([0.7, -1.1, 2.3], scale, [10.0, -23.0, 47.0]);
        let input = oracle::matrix64(source);
        let inverse = oracle::columns64(input.try_inverse_trs(1e-12).unwrap());
        oracle::assert_relative_equal(oracle::multiply(source, inverse), identity, 2e-12);
        oracle::assert_relative_equal(oracle::multiply(inverse, source), identity, 2e-12);
        let input = oracle::matrix32(source);
        let source = oracle::columns32(input);
        let inverse = oracle::columns32(input.try_inverse_trs(1e-5).unwrap());
        oracle::assert_relative_equal(oracle::multiply(source, inverse), identity, 3e-5);
        oracle::assert_relative_equal(oracle::multiply(inverse, source), identity, 3e-5);
    }
}
