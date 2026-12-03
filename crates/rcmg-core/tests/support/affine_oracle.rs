//! 验收专用 f64 列主序矩阵：逐轴矩阵相乘，不调用生产旋转/求逆。

use rcmg_core::{Mat4, XYZW};

pub type Matrix = [[f64; 4]; 4];

pub fn multiply(left: Matrix, right: Matrix) -> Matrix {
    core::array::from_fn(|column| {
        core::array::from_fn(|row| (0..4).map(|k| left[k][row] * right[column][k]).sum())
    })
}

pub fn euler_matrix(angles: [f64; 3], scale: [f64; 3], translation: [f64; 3]) -> Matrix {
    let [roll, pitch, yaw] = angles;
    let (sr, cr) = roll.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let (sy, cy) = yaw.sin_cos();
    let x = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, cr, sr, 0.0],
        [0.0, -sr, cr, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let y = [
        [cp, 0.0, -sp, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [sp, 0.0, cp, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let z = [
        [cy, sy, 0.0, 0.0],
        [-sy, cy, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let mut result = multiply(z, multiply(y, x));
    for (column, scale) in result[..3].iter_mut().zip(scale) {
        for value in &mut column[..3] {
            *value *= scale;
        }
    }
    result[3] = [translation[0], translation[1], translation[2], 1.0];
    result
}

pub fn matrix64(columns: Matrix) -> Mat4<f64> {
    let c = |v: [f64; 4]| XYZW::new(v[0], v[1], v[2], v[3]);
    Mat4::from_cols(c(columns[0]), c(columns[1]), c(columns[2]), c(columns[3]))
}

pub fn matrix32(columns: Matrix) -> Mat4<f32> {
    let c = |v: [f64; 4]| XYZW::new(v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32);
    Mat4::from_cols(c(columns[0]), c(columns[1]), c(columns[2]), c(columns[3]))
}

pub fn columns64(matrix: Mat4<f64>) -> Matrix {
    [matrix.x_axis, matrix.y_axis, matrix.z_axis, matrix.w_axis].map(|c| c.to_array())
}

pub fn columns32(matrix: Mat4<f32>) -> Matrix {
    [matrix.x_axis, matrix.y_axis, matrix.z_axis, matrix.w_axis]
        .map(|c| c.to_array().map(f64::from))
}

pub fn assert_relative_equal(actual: Matrix, expected: Matrix, tolerance: f64) {
    for (column, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        let maximum = expected
            .iter()
            .fold(0.0_f64, |m, v| m.max(v.abs()))
            .max(f64::MIN_POSITIVE);
        for (row, (&actual, expected)) in actual.iter().zip(expected).enumerate() {
            assert!(actual.is_finite());
            let error = (actual / maximum - expected / maximum).abs();
            assert!(
                error <= tolerance,
                "列{column}行{row}: {actual} vs {expected}, normalized error={error}"
            );
        }
    }
}
