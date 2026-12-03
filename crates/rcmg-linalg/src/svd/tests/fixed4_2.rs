use crate::svd::SVD4;
use rcmg_core::Mat4;
#[test]
fn test_svd4_zero_matrix() {
    let matrix = Mat4::<f32>::zero();
    let svd = SVD4::decompose(matrix, 100, 1e-10_f32).unwrap();
    assert!(svd.singular_values.x.abs() < 1e-6_f32);
    assert!(svd.singular_values.y.abs() < 1e-6_f32);
    assert!(svd.singular_values.z.abs() < 1e-6_f32);
    assert!(svd.singular_values.w.abs() < 1e-6_f32);
}
