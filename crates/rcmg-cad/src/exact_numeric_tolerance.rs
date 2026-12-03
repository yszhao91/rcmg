//! 精确建模算法共享的有限精度容差预算。

use rcmg_core::XYZ;

/// 返回两个显式几何容差与坐标量级舍入界组成的累计预算。
///
/// 舍入项采用 8 ULP 的保守上界，只吸收 f32 坐标变换和解析曲线求值的量化尾差；
/// 调用方仍必须把实测残差写入局部拓扑实体，禁止借此放宽操作全局容差。
pub(crate) fn accumulated_tolerance_budget(
    first_tolerance: f32,
    second_tolerance: f32,
    first_point: XYZ<f32>,
    second_point: XYZ<f32>,
) -> Option<f32> {
    if !first_tolerance.is_finite()
        || first_tolerance < 0.0
        || !second_tolerance.is_finite()
        || second_tolerance < 0.0
    {
        return None;
    }
    let coordinate_scale = max_abs_component(first_point)
        .max(max_abs_component(second_point))
        .max(1.0);
    let budget = first_tolerance
        + second_tolerance
        + coordinate_scale * f32::EPSILON * 8.0;
    budget.is_finite().then_some(budget)
}

/// 曲面反参数化使用的认证容差，合并显式几何预算、存储 ULP 与解析运算误差。
///
/// 投影内部包含归一化、乘加和三角函数，八个 ULP 只覆盖这些有限次舍入传播；
/// 真正离开曲面的样本仍须由回代残差认证拒绝。
pub(crate) fn certified_surface_projection_tolerance(
    point: XYZ<f32>,
    geometric_tolerance: f32,
) -> f32 {
    if !geometric_tolerance.is_finite() || geometric_tolerance < 0.0 {
        return f32::NAN;
    }
    let numerical_floor = [point.x, point.y, point.z]
        .into_iter()
        .map(coordinate_ulp)
        .fold(0.0_f32, f32::max)
        * 8.0;
    let analytic_floor = max_abs_component(point).max(1.0) * f32::EPSILON * 8.0;
    geometric_tolerance.max(numerical_floor.max(analytic_floor))
}

/// 曲面回代残差使用的认证上限，覆盖两侧量化与有限次解析运算的相对误差。
pub(crate) fn certified_projection_residual_limit(
    point: XYZ<f32>,
    evaluated: XYZ<f32>,
    geometric_tolerance: f32,
) -> f32 {
    if !geometric_tolerance.is_finite() || geometric_tolerance < 0.0 {
        return f32::NAN;
    }
    let numerical_floor = [
        point.x,
        point.y,
        point.z,
        evaluated.x,
        evaluated.y,
        evaluated.z,
    ]
    .into_iter()
    .map(coordinate_ulp)
    .fold(0.0_f32, f32::max)
        * 8.0;
    let analytic_scale = max_abs_component(point)
        .max(max_abs_component(evaluated))
        .max(1.0);
    let analytic_floor = analytic_scale * f32::EPSILON * 8.0;
    geometric_tolerance.max(numerical_floor.max(analytic_floor))
}

/// 按 IEEE-754 有序位模式判断两个有限参数是否属于同一数值身份。
///
/// 参数身份不消费模型长度容差；调用方必须显式给出可接受的舍入 ULP 数。
pub(crate) fn same_parameter_ulp(first: f32, second: f32, maximum_ulps: u32) -> bool {
    first.is_finite()
        && second.is_finite()
        && ordered_bits(first).abs_diff(ordered_bits(second)) <= maximum_ulps
}

fn ordered_bits(value: f32) -> u32 {
    let bits = value.to_bits();
    if bits & 0x8000_0000 == 0 {
        bits | 0x8000_0000
    } else {
        !bits
    }
}

fn max_abs_component(point: XYZ<f32>) -> f32 {
    point.x.abs().max(point.y.abs()).max(point.z.abs())
}

fn coordinate_ulp(value: f32) -> f32 {
    if !value.is_finite() {
        return f32::INFINITY;
    }
    (value.next_up() - value)
        .abs()
        .max((value - value.next_down()).abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_contains_explicit_tolerances_and_finite_roundoff() {
        let budget = accumulated_tolerance_budget(
            1.0e-6,
            2.0e-6,
            XYZ::new(2.0, -4.0, 1.0),
            XYZ::new(3.0, 1.0, 0.0),
        )
        .unwrap();
        assert!(budget > 3.0e-6);
        assert!(budget < 8.0e-6);
    }

    #[test]
    fn invalid_tolerance_has_no_budget() {
        assert!(
            accumulated_tolerance_budget(
                f32::NAN,
                1.0e-6,
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(0.0, 0.0, 0.0),
            )
            .is_none()
        );
    }

    #[test]
    fn parameter_identity_is_ulp_bounded_across_zero() {
        assert!(same_parameter_ulp(-0.0, 0.0, 1));
        assert!(same_parameter_ulp(1.0, f32::from_bits(1.0_f32.to_bits() + 2), 2));
        assert!(!same_parameter_ulp(1.0, f32::from_bits(1.0_f32.to_bits() + 3), 2));
    }

    #[test]
    fn projection_budget_tracks_high_coordinate_ulp() {
        let point = XYZ::new(43.0, 0.0, 0.0);
        let tolerance = certified_surface_projection_tolerance(point, 1.0e-7);
        assert!(tolerance >= (43.0_f32.next_up() - 43.0) * 8.0);
        assert!(tolerance > 1.0e-7);
        assert_eq!(
            certified_projection_residual_limit(point, point, 1.0e-7),
            tolerance
        );
    }

    #[test]
    fn projection_budget_covers_unit_scale_analytic_roundoff() {
        let point = XYZ::new(-0.75, 2.0, 0.0);
        let evaluated = XYZ::new(-0.75, 2.0 + f32::EPSILON * 6.0, 0.0);
        let budget = certified_projection_residual_limit(point, evaluated, 1.0e-7);

        assert!(budget >= 2.0 * f32::EPSILON * 8.0);
        assert!((evaluated - point).length() <= budget);
    }
}
