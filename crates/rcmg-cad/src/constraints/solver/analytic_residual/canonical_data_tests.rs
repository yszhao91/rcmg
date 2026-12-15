//! 真实CAD投影后的原XYZ/Jet残差；解析oracle不调用库内求导实现。
use super::*;
use crate::constraints::{CurveParameter, EntityId};
use rcmg_calculus::{SecondOrderDual64, try_evaluate_value_jacobian_hessians};
use rcmg_curve::ParametricCurve;

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 2.0e-12,
        "{actual} != {expected}"
    );
}

#[test]
fn actual_point_distance_preserves_gradient_and_cross_entity_hessian() {
    // m坐标；目标距离2m，当前距离5m。距离函数的Hessian为(I-uuᵀ)/r。
    let entities = [
        GeometricEntity::Point(XYZ::new(1.0, 2.0, 3.0)),
        GeometricEntity::Point(XYZ::new(4.0, 6.0, 3.0)),
    ];
    let constraints = [Constraint::Distance {
        entity_a: EntityId(0),
        entity_b: EntityId(1),
        distance: 2.0,
    }];
    let result = try_evaluate_value_jacobian_hessians(
        &[1.0, 2.0, 3.0, 4.0, 6.0, 3.0],
        |state: &[SecondOrderDual64]| {
            all(
                &constraints,
                &entities,
                state,
                &crate::constraints::types::Shape::layout(entities.len(), &constraints, &[]),
            )
        },
    )
    .unwrap();
    close(result.values[0], 3.0);
    let jacobian = result.jacobian.to_dense().unwrap();
    let hessian = result.hessians[0].to_dense().unwrap();
    let block = [[0.128, -0.096, 0.0], [-0.096, 0.072, 0.0], [0.0, 0.0, 0.2]];
    for row in 0..6 {
        close(jacobian[(0, row)], [-0.6, -0.8, 0.0, 0.6, 0.8, 0.0][row]);
        for column in 0..6 {
            let sign = if row / 3 == column / 3 { 1.0 } else { -1.0 };
            close(hessian[(row, column)], sign * block[row % 3][column % 3]);
        }
    }
}

#[test]
fn actual_curve_point_preserves_control_parameter_mixed_hessian() {
    // 原作者顺序：目标点xyz，三个Bezier控制点xyz，再接原生无量纲参数。
    let entities = [
        GeometricEntity::Point(XYZ::new(1.0, 2.0, 3.0)),
        GeometricEntity::Curve(ParametricCurve::Bezier {
            control_points: alloc::vec![
                XYZ::ZERO,
                XYZ::new(1.0, 2.0, 0.0),
                XYZ::new(3.0, 0.0, 0.0)
            ],
        }),
        GeometricEntity::Parameter(CurveParameter {
            value: 0.4,
            minimum: 0.0,
            maximum: 1.0,
            periodic: false,
        }),
    ];
    let constraints = [Constraint::PointOnCurve {
        point: EntityId(0),
        curve: EntityId(1),
        parameter: EntityId(2),
    }];
    let mut state = alloc::vec![1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0, 2.0, 0.0, 3.0, 0.0, 0.0];
    // 取二进制精确参数，分离原宿主f32夹域策略与本片导数/数据合同。
    let t = 0.375;
    state.push(t);
    let result =
        try_evaluate_value_jacobian_hessians(&state, |variables: &[SecondOrderDual64]| {
            all(
                &constraints,
                &entities,
                variables,
                &crate::constraints::types::Shape::layout(entities.len(), &constraints, &[]),
            )
        })
        .unwrap();
    let basis = [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
    let first = [-2.0 * (1.0 - t), 2.0 - 4.0 * t, 2.0 * t];
    let second = [2.0, -4.0, 2.0];
    let jacobian = result.jacobian.to_dense().unwrap();
    for axis in 0..3 {
        let expected = state[axis]
            - (0..3)
                .map(|i| basis[i] * state[3 + 3 * i + axis])
                .sum::<f64>();
        close(result.values[axis], expected);
        let hessian = result.hessians[axis].to_dense().unwrap();
        for column in 0..13 {
            let derivative = if column < 3 {
                if column == axis { 1.0 } else { 0.0 }
            } else if column < 12 {
                if (column - 3) % 3 == axis {
                    -basis[(column - 3) / 3]
                } else {
                    0.0
                }
            } else {
                -(0..3)
                    .map(|i| first[i] * state[3 + 3 * i + axis])
                    .sum::<f64>()
            };
            close(jacobian[(axis, column)], derivative);
            for row in 0..13 {
                let expected = if row == 12 && column == 12 {
                    -(0..3)
                        .map(|i| second[i] * state[3 + 3 * i + axis])
                        .sum::<f64>()
                } else {
                    let control = if row == 12 {
                        column
                    } else if column == 12 {
                        row
                    } else {
                        0
                    };
                    if (3..12).contains(&control) && (control - 3) % 3 == axis {
                        -first[(control - 3) / 3]
                    } else {
                        0.0
                    }
                };
                close(hessian[(row, column)], expected);
            }
        }
    }
}
