//! 同一XYZ/CurveJet承载稀疏微分；验证数据及代数，不冒充可微曲线内核已归集。
use rcmg_calculus::{evaluate_value_and_jacobian, evaluate_value_jacobian_hessians};
use rcmg_core::XYZ;
use rcmg_curve::CurveJet;
use rcmg_traits::DifferentiableScalar;

/// q(u)=(a*u²,b*u,c)，u=2。a/b/c单位m，u无量纲。
/// 独立手算的Jet用于验证原数据与Calculus联用，不提供第二份库求值入口。
fn outputs<S: DifferentiableScalar>(v: &[S]) -> Vec<S> {
    let jet = CurveJet {
        point: XYZ::new(
            v[0].clone() * S::constant(4.0),
            v[1].clone() * S::constant(2.0),
            v[2].clone(),
        ),
        first: XYZ::new(
            v[0].clone() * S::constant(4.0),
            v[1].clone(),
            S::constant(0.0),
        ),
        second: XYZ::new(
            v[0].clone() * S::constant(2.0),
            S::constant(0.0),
            S::constant(0.0),
        ),
    };
    // 乘除/双负号须保原变量身份；不可Copy的梯度不经普通浮点中转。
    let point = -(-((jet.point * S::constant(2.0)) / S::constant(2.0)));
    let axis = XYZ::new(1.0, 2.0, 3.0).map_ref(|value| S::constant(*value));
    vec![
        point.length_squared(),
        jet.first.cross(axis).dot(jet.second),
    ]
}

#[test]
fn same_original_data_supports_noncopy_sparse_jacobian() {
    let result = evaluate_value_and_jacobian(&[1.25, -2.0, 0.5], outputs).unwrap();
    assert_eq!(result.values.as_slice(), &[41.25, -15.0]);
    let jacobian = result.jacobian.to_dense().unwrap();
    for (row, expected) in [[40.0, -16.0, 1.0], [-12.0, 7.5, 0.0]].iter().enumerate() {
        for column in 0..3 {
            assert_eq!(jacobian[(row, column)], expected[column]);
        }
    }
}

#[test]
fn same_data_and_arithmetic_preserve_mixed_hessian_entries() {
    let result = evaluate_value_jacobian_hessians(&[1.25, -2.0, 0.5], outputs).unwrap();
    assert_eq!(result.values.as_slice(), &[41.25, -15.0]);
    let first = result.hessians[0].to_dense().unwrap();
    let second = result.hessians[1].to_dense().unwrap();
    for row in 0..3 {
        for column in 0..3 {
            assert_eq!(
                first[(row, column)],
                if row == column {
                    [32.0, 8.0, 2.0][row]
                } else {
                    0.0
                }
            );
            assert_eq!(
                second[(row, column)],
                if (row, column) == (0, 1) || (row, column) == (1, 0) {
                    6.0
                } else {
                    0.0
                }
            );
        }
    }
}
