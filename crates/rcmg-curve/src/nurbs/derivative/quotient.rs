//! 同一有理商递推为单阶和Jet服务；仅保degree+1阶环形工作区。
use super::HomogeneousPoint;
use crate::CurveJet;
use rcmg_core::XYZ;
use rcmg_traits::DifferentiableScalar;

pub(super) fn derivative<T: DifferentiableScalar>(
    homogeneous: &[HomogeneousPoint<T>],
    order: usize,
) -> XYZ<T> {
    let mut value = zero();
    project(homogeneous, order, |_, result| value = result);
    value
}

pub(super) fn jet<T: DifferentiableScalar>(homogeneous: &[HomogeneousPoint<T>]) -> CurveJet<T> {
    let mut result = CurveJet {
        point: zero(),
        first: zero(),
        second: zero(),
    };
    project(homogeneous, 2, |order, value| match order {
        0 => result.point = value,
        1 => result.first = value,
        _ => result.second = value,
    });
    result
}

fn project<T: DifferentiableScalar>(
    homogeneous: &[HomogeneousPoint<T>],
    order: usize,
    mut emit: impl FnMut(usize, XYZ<T>),
) {
    let denominator = homogeneous[0].weight.clone();
    let slots = homogeneous.len();
    let mut rational = alloc::vec![zero();slots];
    rational[0] = homogeneous[0].numerator.clone() / denominator.clone();
    emit(0, rational[0].clone());
    for derivative_order in 1..=order {
        let mut numerator = homogeneous
            .get(derivative_order)
            .map_or_else(zero, |v| v.numerator.clone());
        for weight_order in 1..=derivative_order.min(slots - 1) {
            let coefficient = binomial::<T>(derivative_order, weight_order);
            numerator = numerator
                - rational[(derivative_order - weight_order) % slots].clone()
                    * (coefficient * homogeneous[weight_order].weight.clone());
        }
        rational[derivative_order % slots] = numerator / denominator.clone();
        emit(derivative_order, rational[derivative_order % slots].clone());
    }
}

fn binomial<T: DifferentiableScalar>(n: usize, k: usize) -> T {
    let reduced = k.min(n - k);
    let mut value = T::constant(1.0);
    for index in 1..=reduced {
        value = value * T::constant((n - (index - 1)) as f64) / T::constant(index as f64);
    }
    value
}

fn zero<T: DifferentiableScalar>() -> XYZ<T> {
    XYZ::new(T::constant(0.0), T::constant(0.0), T::constant(0.0))
}
