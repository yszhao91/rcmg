//! 七域 N3：实际可表示节点、非对称二阶格式及 Hessian 真实消费者。
use rcmg_calculus::{
    FiniteDifferenceError, FiniteDifferenceOptions, FiniteDifferenceScheme,
    finite_difference_hessian, finite_difference_jacobian,
};

fn options(step: f64, scheme: FiniteDifferenceScheme) -> FiniteDifferenceOptions {
    FiniteDifferenceOptions {
        absolute_step: step,
        relative_step: 0.0,
        scheme,
    }
}

#[test]
fn identity_derivative_uses_representable_perturbation() {
    for sign in [-1.0, 1.0] {
        for scheme in [
            FiniteDifferenceScheme::Forward,
            FiniteDifferenceScheme::Central,
        ] {
            let report =
                finite_difference_jacobian(&[sign * 1.0e16], |x| vec![x[0]], options(3.0, scheme))
                    .unwrap();
            assert!((report.jacobian[(0, 0)] - 1.0).abs() < 1.0e-14);
        }
    }
}

#[test]
fn asymmetric_nodes_preserve_quadratic_derivative() {
    // 2^53 两边 ulp 不同：请求1.25，实际向前2、向后1，割线不能等权平均。
    let origin = 2.0_f64.powi(53);
    assert_eq!((origin + 1.25) - origin, 2.0);
    assert_eq!(origin - (origin - 1.25), 1.0);
    let report = finite_difference_jacobian(
        &[origin],
        |x| {
            let delta = x[0] - origin;
            vec![delta * delta + 3.0 * delta + 7.0]
        },
        options(1.25, FiniteDifferenceScheme::Central),
    )
    .unwrap();
    assert!((report.jacobian[(0, 0)] - 3.0).abs() < 1.0e-14);
    assert_eq!(report.function_evaluations, 3);
}

#[test]
fn hessian_reuses_actual_step_contract() {
    // 解析梯度 (2u+3v, 3u+4v)，Hessian 为 [[2,3],[3,4]]。
    let origin = 1.0e16;
    let report = finite_difference_hessian(
        &[origin, -origin],
        |x| {
            let (u, v) = (x[0] - origin, x[1] + origin);
            vec![2.0 * u + 3.0 * v, 3.0 * u + 4.0 * v]
        },
        options(3.0, FiniteDifferenceScheme::Central),
    )
    .unwrap();
    for (actual, expected) in report.hessian.as_slice().iter().zip([2.0, 3.0, 3.0, 4.0]) {
        assert!((actual - expected).abs() < 1.0e-14);
    }
}

#[test]
fn invalid_perturbations_never_reach_domain_function() {
    for scheme in [
        FiniteDifferenceScheme::Forward,
        FiniteDifferenceScheme::Central,
    ] {
        for (point, step, expected) in [
            (f64::MAX, f64::MAX, FiniteDifferenceError::StepOverflow),
            (-f64::MAX, f64::MAX, FiniteDifferenceError::StepOverflow),
            (1.0e16, 0.1, FiniteDifferenceError::StepUnderflow),
        ] {
            let result = finite_difference_jacobian(
                &[point],
                |x| {
                    assert!(x[0].is_finite());
                    vec![x[0]]
                },
                options(step, scheme),
            );
            // 单侧 -MAX + MAX 是合法扰动；中心的负向扰动才溢出。
            if point < 0.0 && scheme == FiniteDifferenceScheme::Forward {
                assert_eq!(result.unwrap().jacobian[(0, 0)], 1.0);
            } else {
                assert_eq!(result.unwrap_err(), expected);
            }
        }
    }
}

#[test]
fn huge_symmetric_steps_do_not_overflow_total_span() {
    let result = finite_difference_jacobian(
        &[0.0],
        |x| vec![x[0]],
        options(f64::MAX, FiniteDifferenceScheme::Central),
    )
    .unwrap();
    assert_eq!(result.jacobian[(0, 0)], 1.0);
}
