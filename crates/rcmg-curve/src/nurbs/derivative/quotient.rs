//! 同一有理商递推为单阶和Jet服务；仅保degree+1阶环形工作区。
use super::HomogeneousPoint;
use crate::CurveJet;
use rcmg_core::{FloatScalar, XYZ};

pub(super) fn derivative<T: FloatScalar>(
    homogeneous: &[HomogeneousPoint<T>],
    order: usize,
) -> XYZ<T> {
    let mut value = XYZ::ZERO;
    project(homogeneous, order, |_, result| value = result);
    value
}

pub(super) fn jet<T: FloatScalar>(homogeneous: &[HomogeneousPoint<T>]) -> CurveJet<T> {
    let mut result = CurveJet {
        point: XYZ::ZERO,
        first: XYZ::ZERO,
        second: XYZ::ZERO,
    };
    project(homogeneous, 2, |order, value| match order {
        0 => result.point = value,
        1 => result.first = value,
        _ => result.second = value,
    });
    result
}

fn project<T: FloatScalar>(
    homogeneous: &[HomogeneousPoint<T>],
    order: usize,
    mut emit: impl FnMut(usize, XYZ<T>),
) {
    let denominator = homogeneous[0].weight;
    let slots = homogeneous.len();
    let mut rational = alloc::vec![XYZ::ZERO;slots];
    rational[0] = homogeneous[0].numerator / denominator;
    emit(0, rational[0]);
    for derivative_order in 1..=order {
        let mut numerator = homogeneous
            .get(derivative_order)
            .map_or(XYZ::ZERO, |v| v.numerator);
        for weight_order in 1..=derivative_order.min(slots - 1) {
            let coefficient = binomial::<T>(derivative_order, weight_order);
            numerator = numerator
                - rational[(derivative_order - weight_order) % slots]
                    * (coefficient * homogeneous[weight_order].weight);
        }
        rational[derivative_order % slots] = numerator / denominator;
        emit(derivative_order, rational[derivative_order % slots]);
    }
}

fn binomial<T: FloatScalar>(n: usize, k: usize) -> T {
    let reduced = k.min(n - k);
    let mut value = T::one();
    for index in 1..=reduced {
        value = value * T::from_f64((n - (index - 1)) as f64) / T::from_f64(index as f64);
    }
    value
}
