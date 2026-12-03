use rcmg_core::{Mat3, Mat4, XYZ, XYZW};

pub fn mat3(a: &[f64]) -> Mat3<f64> {
    Mat3::from_cols(
        XYZ::new(a[0], a[3], a[6]),
        XYZ::new(a[1], a[4], a[7]),
        XYZ::new(a[2], a[5], a[8]),
    )
}
pub fn mat4(a: &[f64]) -> Mat4<f64> {
    Mat4::from_cols(
        XYZW::new(a[0], a[4], a[8], a[12]),
        XYZW::new(a[1], a[5], a[9], a[13]),
        XYZW::new(a[2], a[6], a[10], a[14]),
        XYZW::new(a[3], a[7], a[11], a[15]),
    )
}
pub fn rows3(m: Mat3<f64>) -> Vec<f64> {
    vec![
        m.x_axis.x, m.y_axis.x, m.z_axis.x, m.x_axis.y, m.y_axis.y, m.z_axis.y, m.x_axis.z,
        m.y_axis.z, m.z_axis.z,
    ]
}
pub fn rows4(m: Mat4<f64>) -> Vec<f64> {
    vec![
        m.x_axis.x, m.y_axis.x, m.z_axis.x, m.w_axis.x, m.x_axis.y, m.y_axis.y, m.z_axis.y,
        m.w_axis.y, m.x_axis.z, m.y_axis.z, m.z_axis.z, m.w_axis.z, m.x_axis.w, m.y_axis.w,
        m.z_axis.w, m.w_axis.w,
    ]
}
pub fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= tolerance,
        "actual={actual} expected={expected} tolerance={tolerance}"
    );
}
pub fn orthogonal(a: &[f64], rows: usize, columns: usize, tolerance: f64) {
    for i in 0..columns {
        for j in 0..columns {
            close(
                (0..rows)
                    .map(|r| a[r * columns + i] * a[r * columns + j])
                    .sum(),
                if i == j { 1.0 } else { 0.0 },
                tolerance,
            );
        }
    }
}
/// 独立构造：坐标平面旋转直接生成正交矩阵，不调用待测分解。
pub fn rotation(n: usize, angle: f64) -> Vec<f64> {
    let mut a = vec![0.0; n * n];
    for i in 0..n {
        a[i * n + i] = 1.0;
    }
    for i in 0..n - 1 {
        for j in i + 1..n {
            let (s, c) = (angle * (i + j + 1) as f64).sin_cos();
            for r in 0..n {
                let p = a[r * n + i];
                let q = a[r * n + j];
                a[r * n + i] = c * p - s * q;
                a[r * n + j] = s * p + c * q;
            }
        }
    }
    a
}
pub fn known_matrix(rows: usize, columns: usize, singular: &[f64], scale: f64) -> Vec<f64> {
    let u = rotation(rows, 0.37);
    let v = rotation(columns, -0.19);
    (0..rows * columns)
        .map(|i| {
            (0..singular.len())
                .map(|k| u[i / columns * rows + k] * singular[k] * v[i % columns * columns + k])
                .sum::<f64>()
                * scale
        })
        .collect()
}
pub fn reconstruction(
    a: &[f64],
    u: &[f64],
    sigma: &[f64],
    v: &[f64],
    shape: (usize, usize),
    scale: f64,
) {
    let (rows, columns) = shape;
    let thin = rows.min(columns);
    for r in 0..rows {
        for c in 0..columns {
            let actual = (0..thin)
                .map(|k| u[r * thin + k] * (sigma[k] / scale) * v[c * columns + k])
                .sum();
            close(actual, a[r * columns + c] / scale, 2e-9);
        }
    }
}
pub fn eigen_residual(a: &[f64], v: &[f64], lambda: &[f64], n: usize, scale: f64) {
    orthogonal(v, n, n, 2e-10);
    for r in 0..n {
        for c in 0..n {
            let av = (0..n).map(|k| (a[r * n + k] / scale) * v[k * n + c]).sum();
            close(av, v[r * n + c] * (lambda[c] / scale), 2e-9);
        }
    }
}
