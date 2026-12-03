//! 平面光伏组件的单面直射功率；辐照度和遮挡由外部环境提供。

use rcmg_core::XYZ;
mod incidence;

/// 直射光伏功率计算中违反输入或数值范围的原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelPowerError {
    /// 光传播向量或板正面法向量包含非有限分量，或为零向量。
    InvalidDirection,
    /// 直射法向辐照度应为有限非负值，单位 W/m²。
    InvalidIrradiance,
    /// 板的有效受光面积应为有限非负值，单位 m²。
    InvalidArea,
    /// 光电效率应在闭区间 [0, 1]。
    InvalidEfficiency,
    /// 遮挡比例应在闭区间 [0, 1]。
    InvalidShadedFraction,
    /// 电功率超过 f64 可表示范围。
    PowerOverflow,
}

/// 返回平板单面光伏组件在给定时刻的直流电功率（W）。
///
/// 光传播方向从光源指向板，法向从板正面向外，两者必须在同一正交坐标系内，
/// 均可为任意长度的有限非零向量。背光和掠射贡献为零。辐照度为垂直于光束
/// 的面上测得的直射功率密度（W/m²），有效面积（m²）沿板面量取，尚未扣除遮挡。
/// 遮挡比例为均匀直射条件下损失的份额，0 全亮、1 全暗；效率为无量纲常数。
/// 辐射散射、反照、局部遮挡引发的串联失配及温度响应需调用方另行建模。
///
/// ```
/// use rcmg_core::XYZ;
/// use rcmg_physics::photovoltaic::direct_panel_power_w;
/// let watts = direct_panel_power_w(
///     XYZ::new(0., -1., 0.), XYZ::new(0., 1., 0.), 1000., 2., 0.2, 0.25,
/// ).unwrap();
/// assert_eq!(watts, 300.);
/// ```
pub fn direct_panel_power_w(
    ray_direction: XYZ<f64>,
    outward_normal: XYZ<f64>,
    direct_normal_irradiance_w_m2: f64,
    active_area_m2: f64,
    efficiency: f64,
    shaded_fraction: f64,
) -> Result<f64, PanelPowerError> {
    if !direct_normal_irradiance_w_m2.is_finite() || direct_normal_irradiance_w_m2 < 0. {
        return Err(PanelPowerError::InvalidIrradiance);
    }
    if !active_area_m2.is_finite() || active_area_m2 < 0. {
        return Err(PanelPowerError::InvalidArea);
    }
    if !(0. ..=1.).contains(&efficiency) {
        return Err(PanelPowerError::InvalidEfficiency);
    }
    if !(0. ..=1.).contains(&shaded_fraction) {
        return Err(PanelPowerError::InvalidShadedFraction);
    }
    let (cosine, cosine_exponent) = incidence::front_cosine(ray_direction, outward_normal)?;
    // 逐项分离二进制指数，避免面积×辐照度提前溢出，或多个衰减项提前下溢。
    let factors = [
        direct_normal_irradiance_w_m2,
        active_area_m2,
        cosine,
        efficiency,
        1. - shaded_fraction,
    ];
    if factors.contains(&0.) {
        return Ok(0.);
    }
    let mut mantissa = 1.;
    let mut exponent = cosine_exponent;
    for value in factors {
        let (fraction, power) = libm::frexp(value);
        mantissa *= fraction;
        exponent += power;
    }
    let watts = libm::scalbn(mantissa, exponent);
    watts
        .is_finite()
        .then_some(watts)
        .ok_or(PanelPowerError::PowerOverflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NORMAL: XYZ<f64> = XYZ::new(0., 1., 0.);

    #[test]
    fn exact_grazing_and_a_representable_watt_at_extreme_incidence() {
        // 5×12 − 4×5 − 8×5 = 0，归一化分量的舍入不能让掠射发电。
        assert_eq!(
            direct_panel_power_w(
                XYZ::new(5., 4., 8.),
                XYZ::new(12., -5., -5.),
                1e16,
                1.,
                1.,
                0.
            ),
            Ok(0.)
        );
        // cos ≈ 2^-2000 本身在 f64 中下溢；乘以两项 2^1000 后恰舍入到 1 W。
        let huge = libm::scalbn(1., 1000);
        let tiny = libm::scalbn(1., -1000);
        assert_eq!(
            direct_panel_power_w(XYZ::new(huge, -tiny, 0.), NORMAL, huge, huge, 1., 0.),
            Ok(1.)
        );
        // 两个极大项相消后，还须保留远小于它们的第三个点积项。
        let watts = direct_panel_power_w(
            XYZ::new(huge, huge, -tiny),
            XYZ::new(1., -1., 1.),
            huge,
            huge,
            1.,
            0.,
        )
        .unwrap();
        assert!((watts - 1. / 6_f64.sqrt()).abs() < 2e-16);
    }

    #[test]
    fn incidence_shade_and_orientation() {
        let oblique = XYZ::new(3., -4., 0.);
        let watts = direct_panel_power_w(oblique, NORMAL, 1000., 2., 0.25, 0.5).unwrap();
        assert!((watts - 200.).abs() < 1e-12);
        for ray in [NORMAL, XYZ::new(1., 0., 0.)] {
            assert_eq!(direct_panel_power_w(ray, NORMAL, 1000., 2., 1., 0.), Ok(0.));
        }
        assert_eq!(
            direct_panel_power_w(-NORMAL, NORMAL, 1000., 2., 0.2, 0.25),
            Ok(300.)
        );
        for (dni, area, efficiency, shade) in [
            (0., 1., 1., 0.),
            (1., 0., 1., 0.),
            (1., 1., 0., 0.),
            (f64::MAX, f64::MAX, 1., 1.),
        ] {
            assert_eq!(
                direct_panel_power_w(-NORMAL, NORMAL, dni, area, efficiency, shade),
                Ok(0.)
            );
        }
    }

    #[test]
    fn scale_independence_and_large_or_tiny_factors() {
        let ray = XYZ::new(0., -f64::from_bits(1), 0.);
        let normal = XYZ::new(0., f64::MAX, 0.);
        assert_eq!(
            direct_panel_power_w(ray, normal, f64::MAX, 2., 0.5, 0.),
            Ok(f64::MAX)
        );
        assert_eq!(
            direct_panel_power_w(ray, normal, 0.5, 2., f64::from_bits(1), 0.),
            Ok(f64::from_bits(1))
        );
        assert_eq!(
            direct_panel_power_w(ray, normal, f64::MAX, 2., 1., 0.),
            Err(PanelPowerError::PowerOverflow)
        );
    }

    #[test]
    fn invalid_inputs_are_reported_even_in_blackout() {
        for vector in [XYZ::new(0., 0., 0.), XYZ::new(f64::INFINITY, 0., 1.)] {
            assert_eq!(
                direct_panel_power_w(vector, NORMAL, 0., 0., 0., 1.),
                Err(PanelPowerError::InvalidDirection)
            );
            assert_eq!(
                direct_panel_power_w(NORMAL, vector, 0., 0., 0., 1.),
                Err(PanelPowerError::InvalidDirection)
            );
        }
        for (dni, area, efficiency, shade, error) in [
            (-1., 1., 1., 0., PanelPowerError::InvalidIrradiance),
            (1., f64::NAN, 1., 0., PanelPowerError::InvalidArea),
            (1., 1., 1.01, 0., PanelPowerError::InvalidEfficiency),
            (1., 1., 1., f64::NAN, PanelPowerError::InvalidShadedFraction),
        ] {
            assert_eq!(
                direct_panel_power_w(-NORMAL, NORMAL, dni, area, efficiency, shade),
                Err(error)
            );
        }
    }
}
