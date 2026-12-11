//! 同一局部基递推承载AD；解析Bernstein与读取预算分别验证。
use core::cell::Cell;
use rcmg_calculus::evaluate_value_jacobian_hessians;
use rcmg_curve::spline_basis::{basis_accumulation, knot_span};
use rcmg_traits::DifferentiableScalar;

fn quadratic<S: DifferentiableScalar>(input: &[S]) -> Vec<S> {
    let t = input[0].clone();
    // 二次夹持节点[0,0,0,1,1,1]的所有局部左右距离分别为t、1-t。
    basis_accumulation(2, S::constant(0.0), S::constant(1.0), |_, _, previous| {
        (
            (S::constant(1.0) - t.clone()) * previous.clone(),
            t.clone() * previous,
        )
    })
}

#[test]
fn original_local_recurrence_preserves_bernstein_jacobian_and_hessian() {
    for t in [0.0, 0.125, 0.37, 0.5, 0.875, 1.0] {
        let out = evaluate_value_jacobian_hessians(&[t], quadratic).unwrap();
        let values = [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
        let first = [-2.0 * (1.0 - t), 2.0 - 4.0 * t, 2.0 * t];
        let second = [2.0, -4.0, 2.0];
        let jac = out.jacobian.to_dense().unwrap();
        for i in 0..3 {
            assert!((out.values[i] - values[i]).abs() < 1.0e-14);
            assert!((jac[(i, 0)] - first[i]).abs() < 1.0e-14);
            assert!((out.hessians[i].to_dense().unwrap()[(0, 0)] - second[i]).abs() < 1.0e-14);
        }
    }
}

#[derive(Clone, Copy)]
struct ReadKnot<'a> {
    value: f64,
    reads: &'a Cell<usize>,
}
impl From<ReadKnot<'_>> for f64 {
    fn from(knot: ReadKnot<'_>) -> Self {
        knot.reads.set(knot.reads.get() + 1);
        knot.value
    }
}

#[test]
fn span_query_borrows_knots_and_keeps_logarithmic_read_budget() {
    let reads = Cell::new(0);
    let count = 65_536;
    let knots = (0..count + 5)
        .map(|i| ReadKnot {
            value: i as f64,
            reads: &reads,
        })
        .collect::<Vec<_>>();
    for (t, span) in [(4.0, 4), (32_768.25, 32_768), (65_536.0, 65_535)] {
        reads.set(0);
        assert_eq!(knot_span(count, 4, &knots, t), span);
        assert!(reads.get() <= 21, "read budget {}", reads.get());
    }
}

#[test]
fn comparison_does_not_round_ad_parameter_to_frozen_f32_knots() {
    let knots = [0.0f32, 0.0, 1.0, 2.0, 2.0];
    assert_eq!(knot_span(3, 1, &knots, 1.0f64 - 2.0f64.powi(-40)), 1);
    assert_eq!(knot_span(3, 1, &knots, 1.0f64), 2);
    assert_eq!(knot_span(3, 1, &knots, 2.0f64), 2);
}

#[test]
fn recurrence_work_is_bounded_by_degree_not_total_control_count() {
    for degree in [1, 2, 4, 8, 16] {
        let calls = Cell::new(0);
        let values = basis_accumulation(degree, 0.0, 1.0, |_, _, previous| {
            calls.set(calls.get() + 1);
            (previous * 0.5, previous * 0.5)
        });
        assert_eq!(values.len(), degree + 1);
        assert_eq!(calls.get(), degree * (degree + 1) / 2);
        assert!((values.iter().sum::<f64>() - 1.0).abs() < 1.0e-14);
    }
}
