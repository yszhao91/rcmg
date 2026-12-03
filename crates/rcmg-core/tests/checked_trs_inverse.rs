//! 独立 f64 矩阵乘法及点往返 oracle；不使用生产 inverse 作期望值。

#[path = "support/affine_oracle.rs"]
mod oracle;

use oracle::*;
use rcmg_core::{Mat4, TrsDecompositionError as Error};

fn assert_inverse(source: Matrix, inverse: Matrix, tolerance: f64) {
    let identity = euler_matrix([0.0; 3], [1.0; 3], [0.0; 3]);
    assert_relative_equal(multiply(source, inverse), identity, tolerance);
    assert_relative_equal(multiply(inverse, source), identity, tolerance);
    for point in [
        [0.0, 0.0, 0.0, 1.0],
        [-3.0, 2.0, 0.25, 1.0],
        [7.0, -5.0, 11.0, 1.0],
    ] {
        let transform = |matrix: Matrix, input: [f64; 4]| {
            core::array::from_fn::<_, 4, _>(|row| {
                (0..4)
                    .map(|column| matrix[column][row] * input[column])
                    .sum::<f64>()
            })
        };
        let actual = transform(inverse, transform(source, point));
        for (&actual, expected) in actual.iter().zip(point) {
            assert!(
                (actual - expected).abs() <= tolerance * 20.0,
                "点往返：{actual} vs {expected}"
            );
        }
    }
}

#[test]
fn reflected_rotated_nonuniform_inputs_have_two_sided_inverse_and_point_roundtrip() {
    for signs in 0..8 {
        let scale = core::array::from_fn(|axis| {
            [2.0, 5.0, 11.0][axis] * if signs & (1 << axis) == 0 { 1.0 } else { -1.0 }
        });
        let source = euler_matrix([0.7, -1.1, 2.3], scale, [10.0, -23.0, 47.0]);
        let input = matrix64(source);
        let before = input;
        let inverse = input.try_inverse_trs(1e-12).unwrap();
        assert_eq!(input, before);
        assert_inverse(columns64(input), columns64(inverse), 2e-12);
        let input = matrix32(source);
        let inverse = input.try_inverse_trs(1e-5).unwrap();
        assert_inverse(columns32(input), columns32(inverse), 3e-5);
    }
}

#[test]
fn scales_whose_fourth_order_determinant_overflows_or_underflows_still_invert() {
    for scale in [1e30, 1e-30] {
        let input = matrix32(euler_matrix([0.0; 3], [scale; 3], [0.0; 3]));
        let inverse = input.try_inverse_trs(1e-5).unwrap();
        assert_inverse(columns32(input), columns32(inverse), 3e-5);
    }
    for scale in [1e200, 1e-200] {
        let input = matrix64(euler_matrix([0.0; 3], [scale; 3], [0.0; 3]));
        let inverse = input.try_inverse_trs(1e-12).unwrap();
        assert_inverse(columns64(input), columns64(inverse), 2e-12);
    }
}

#[test]
fn nonuniform_rotated_inverse_is_allowed_to_be_general_affine() {
    let input = matrix32(euler_matrix(
        [0.7, -1.1, 2.3],
        [2.0, 3.0, 4.0],
        [1.0, 2.0, 3.0],
    ));
    let inverse = input.try_inverse_trs(1e-5).unwrap();
    assert_inverse(columns32(input), columns32(inverse), 3e-5);
    assert_eq!(
        inverse.try_to_scale_rotation_translation(1e-5),
        Err(Error::Shear)
    );
}

#[test]
fn singular_nonaffine_shear_and_nonfinite_inputs_do_not_fall_back_to_identity() {
    let mut input = Mat4::<f32>::IDENTITY;
    input.x_axis.x = 0.0;
    assert_eq!(input.try_inverse_trs(1e-5), Err(Error::Singular));
    input = Mat4::IDENTITY;
    input.x_axis.w = f32::MIN_POSITIVE;
    assert_eq!(input.try_inverse_trs(1e-5), Err(Error::NonAffine));
    input = Mat4::IDENTITY;
    input.y_axis.x = 0.25;
    assert_eq!(input.try_inverse_trs(1e-5), Err(Error::Shear));
    input = Mat4::IDENTITY;
    input.w_axis.x = f32::INFINITY;
    assert_eq!(input.try_inverse_trs(1e-5), Err(Error::NonFinite));
}

#[test]
fn unrepresentable_reciprocal_and_inverse_translation_fail_explicitly() {
    let mut input = Mat4::<f32>::IDENTITY;
    input.x_axis.x = f32::from_bits(1);
    assert_eq!(input.try_inverse_trs(1e-5), Err(Error::Unrepresentable));
    input.x_axis.x = 0.5;
    input.w_axis.x = f32::MAX;
    assert_eq!(input.try_inverse_trs(1e-5), Err(Error::Unrepresentable));
    let mut input = Mat4::<f64>::IDENTITY;
    input.z_axis.z = f64::from_bits(1);
    assert_eq!(input.try_inverse_trs(1e-12), Err(Error::Unrepresentable));
    input.z_axis.z = 0.5;
    input.w_axis.z = f64::MAX;
    assert_eq!(input.try_inverse_trs(1e-12), Err(Error::Unrepresentable));
}

#[test]
fn large_translation_projection_is_divided_before_an_overflowing_dot_product() {
    let angles = [0.7, -1.1, 2.3];
    let scale = f64::from(f32::MAX) / 4.0;
    let source = euler_matrix(angles, [scale; 3], [f64::from(f32::MAX); 3]);
    let inverse = matrix32(source).try_inverse_trs(1e-5).unwrap();
    let rotation = euler_matrix(angles, [1.0; 3], [0.0; 3]);
    let mut expected = [[0.0; 4]; 4];
    for (column, values) in expected[..3].iter_mut().enumerate() {
        for (row, value) in values[..3].iter_mut().enumerate() {
            *value = rotation[row][column] / scale;
        }
    }
    expected[3] = [0.0, 0.0, 0.0, 1.0];
    for (axis, value) in expected[3][..3].iter_mut().enumerate() {
        *value = -rotation[axis][..3].iter().sum::<f64>() * 4.0;
    }
    assert_relative_equal(columns32(inverse), expected, 3e-5);
    let scale = f64::MAX / 4.0;
    let input = matrix64(euler_matrix(angles, [scale; 3], [f64::MAX; 3]));
    let inverse = input.try_inverse_trs(1e-12).unwrap();
    for (column, values) in expected[..3].iter_mut().enumerate() {
        for (row, value) in values[..3].iter_mut().enumerate() {
            *value = rotation[row][column] / scale;
        }
    }
    assert_relative_equal(columns64(inverse), expected, 3e-12);
}
