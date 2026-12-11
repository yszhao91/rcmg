//! 实际CAD冻结节点投影复用公共局部基；解析oracle覆盖二阶与端点。
extern crate alloc;
use alloc::vec::Vec;
use rcmg_calculus::{SecondOrderDual64, evaluate_value_jacobian_hessians};
use rcmg_core::XYZ;
use rcmg_curve::nurbs::{FrozenNurbsView, NurbsProjectionError};
use rcmg_traits::DifferentiableScalar;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 2.0e-12 * (1.0 + b.abs()), "{a} != {b}");
}

fn weighted<S: DifferentiableScalar>(v: &[S]) -> Vec<S> {
    let points = (0..3)
        .map(|i| XYZ::new(v[i].clone(), S::constant(0.0), S::constant(0.0)))
        .collect::<Vec<_>>();
    let t = v[3].clone();
    let u = S::constant(1.0) - t.clone();
    let a = u.clone() * u.clone();
    let b = S::constant(4.0) * t.clone() * u;
    let c = t.clone() * t;
    let expected = (v[0].clone() * a.clone() + v[1].clone() * b.clone() + v[2].clone() * c.clone())
        / (a + b + c);
    let actual = sample(
        2,
        &points,
        &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        &[1.0, 2.0, 1.0],
        v[3].clone(),
    )
    .x;
    alloc::vec![actual, expected]
}

#[test]
fn weighted_control_and_parameter_mixed_hessian_matches_closed_form() {
    for t in [0.0, 0.125, 0.37, 0.5, 0.875, 1.0] {
        let result = evaluate_value_jacobian_hessians(&[1.5, -2.0, 4.0, t], weighted).unwrap();
        close(result.values[0], result.values[1]);
        let jac = result.jacobian.to_dense().unwrap();
        let a = result.hessians[0].to_dense().unwrap();
        let b = result.hessians[1].to_dense().unwrap();
        for i in 0..4 {
            close(jac[(0, i)], jac[(1, i)]);
            for j in 0..4 {
                close(a[(i, j)], b[(i, j)]);
            }
        }
    }
}

#[test]
fn nonclamped_endpoint_uses_inside_span_not_two_active_base_intervals() {
    // 线性均匀曲线x=t-1，native域[1,4]；右端应为内部单侧导数1、Hessian0。
    let points = (0..4)
        .map(|i| {
            XYZ::new(
                SecondOrderDual64::constant(i as f64),
                SecondOrderDual64::constant(0.0),
                SecondOrderDual64::constant(0.0),
            )
        })
        .collect::<Vec<_>>();
    for t in [1.0, 1.25, 2.0, 2.75, 4.0] {
        let result = evaluate_value_jacobian_hessians(&[t], |v| {
            alloc::vec![
                sample(
                    1,
                    &points,
                    &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0],
                    &[1.0; 4],
                    v[0].clone()
                )
                .x
            ]
        })
        .unwrap();
        close(result.values[0], t - 1.0);
        close(result.jacobian.to_dense().unwrap()[(0, 0)], 1.0);
        close(result.hessians[0].to_dense().unwrap()[(0, 0)], 0.0);
    }
}

#[test]
fn polynomial_basis_preserves_known_native_first_and_second_derivatives() {
    for degree in [2usize, 3, 5, 8] {
        let points = (0..=degree)
            .map(|i| {
                XYZ::new(
                    SecondOrderDual64::constant(i as f64 / degree as f64),
                    SecondOrderDual64::constant(
                        (i * i.saturating_sub(1)) as f64 / (degree * (degree - 1)) as f64,
                    ),
                    SecondOrderDual64::constant(0.0),
                )
            })
            .collect::<Vec<_>>();
        let knots = (0..2 * (degree + 1))
            .map(|i| if i <= degree { 0.0 } else { 1.0 })
            .collect::<Vec<_>>();
        for t in [0.0, 0.125, 0.37, 0.75, 1.0] {
            let result = evaluate_value_jacobian_hessians(&[t], |v| {
                sample(
                    degree,
                    &points,
                    &knots,
                    &alloc::vec![1.0;degree+1],
                    v[0].clone(),
                )
                .into_iter()
                .collect()
            })
            .unwrap();
            let jac = result.jacobian.to_dense().unwrap();
            for (axis, value, first, second) in [
                (0, t, 1.0, 0.0),
                (1, t * t, 2.0 * t, 2.0),
                (2, 0.0, 0.0, 0.0),
            ] {
                close(result.values[axis], value);
                close(jac[(axis, 0)], first);
                close(result.hessians[axis].to_dense().unwrap()[(0, 0)], second);
            }
        }
    }
}

#[test]
fn frozen_nonuniform_repeated_knots_reproduce_greville_line_without_extra_f32_rounding() {
    // Greville横坐标保证任意合法节点的B样条重现x=t；含重复非二进制节点。
    // 作者节点仍为原f32，优化状态与计算为f64，不应再对节点差作一次f32舍入。
    let knots = [
        0.0f32, 0.0, 0.0, 0.0, 0.11, 0.37, 0.37, 0.83, 1.0, 1.0, 1.0, 1.0,
    ];
    let points = (0..8)
        .map(|i| {
            let x = knots[i + 1..i + 4]
                .iter()
                .map(|k| f64::from(*k))
                .sum::<f64>()
                / 3.0;
            XYZ::new(
                SecondOrderDual64::constant(x),
                SecondOrderDual64::constant(2.0 * x + 1.0),
                SecondOrderDual64::constant(0.0),
            )
        })
        .collect::<Vec<_>>();
    for t in [
        0.0,
        f64::from(knots[4]),
        0.2,
        f64::from(knots[5]),
        0.6,
        f64::from(knots[7]),
        1.0,
    ] {
        let result = evaluate_value_jacobian_hessians(&[t], |v| {
            sample(3, &points, &knots, &[1.0; 8], v[0].clone())
                .into_iter()
                .collect()
        })
        .unwrap();
        let jac = result.jacobian.to_dense().unwrap();
        for (axis, value, first) in [(0, t, 1.0), (1, 2.0 * t + 1.0, 2.0), (2, 0.0, 0.0)] {
            close(result.values[axis], value);
            close(jac[(axis, 0)], first);
            close(result.hessians[axis].to_dense().unwrap()[(0, 0)], 0.0);
        }
    }
}

// 测试只将同一控制数组借用投影给宿主入口，不增加运行时数学门面。
fn sample<S: DifferentiableScalar>(
    degree: usize,
    points: &[XYZ<S>],
    knots: &[f32],
    weights: &[f32],
    t: S,
) -> XYZ<S> {
    FrozenNurbsView::new(points.len(), degree, knots, weights, false)
        .unwrap()
        .jet_with(t, usize::MAX, |i| {
            Ok::<_, core::convert::Infallible>(points[i].clone())
        })
        .unwrap()
        .point
}

#[test]
fn actual_projection_reads_only_active_controls_and_preserves_lookup_errors() {
    use core::cell::Cell;
    let count = 4096;
    let degree = 3;
    let knots = (0..count + degree + 1)
        .map(|i| i as f32)
        .collect::<Vec<_>>();
    let weights = alloc::vec![1.0;count];
    let reads = Cell::new(0);
    let view = FrozenNurbsView::new(count, degree, &knots, &weights, false).unwrap();
    let out = view
        .jet_with(2048.25f64, usize::MAX, |index| {
            reads.set(reads.get() + 1);
            Ok::<_, core::convert::Infallible>(XYZ::new(index as f64, 0.0, 0.0))
        })
        .unwrap();
    close(out.point.x, 2046.25);
    assert_eq!(reads.get(), degree + 1);
    let error = view
        .jet_with(2048.25f64, usize::MAX, |_| {
            Err::<XYZ<f64>, _>("test projection refused")
        })
        .unwrap_err();
    assert!(matches!(
        error,
        NurbsProjectionError::Source {
            error: "test projection refused",
            ..
        }
    ));
    let before = reads.get();
    let error = view
        .jet_with(2048.25f64, 0, |_| {
            reads.set(reads.get() + 1);
            Ok::<_, core::convert::Infallible>(XYZ::new(0.0, 0.0, 0.0))
        })
        .unwrap_err();
    assert!(matches!(error, NurbsProjectionError::WorkBudget));
    assert_eq!(reads.get(), before);
}
