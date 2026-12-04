//! 正面余弦以尾数与指数传给功率乘积，保留精确掠射与极小正入射。
use super::{PanelPowerError, XYZ};
use rcmg_scalar::Expansion64;

pub(super) fn front_cosine(ray: XYZ<f64>, normal: XYZ<f64>) -> Result<(f64, i32), PanelPowerError> {
    let (ray_length, ray_exp) = scaled_length(ray)?;
    let (normal_length, normal_exp) = scaled_length(normal)?;
    let mut terms = [(0., 0., i32::MIN); 3];
    let mut count = 0;
    for (a, b) in [(ray.x, normal.x), (ray.y, normal.y), (ray.z, normal.z)] {
        if a != 0. && b != 0. {
            let (left, le) = libm::frexp(-a);
            let (right, re) = libm::frexp(b);
            terms[count] = (left, right, le + re);
            count += 1;
        }
    }
    let mut pending = &mut terms[..count];
    pending.sort_unstable_by_key(|term| core::cmp::Reverse(term.2));
    while let Some(&(_, _, anchor)) = pending.first() {
        // 每个乘积至多 106 个有效位。三项中若前两项在相近指数上相消，
        // 必须保留精确余项；若组内和为零，则从下一组的真实指数重新开始。
        let split = pending.partition_point(|t| anchor - t.2 <= 512);
        let (group, rest) = pending.split_at_mut(split);
        let mut sum = 0.;
        let mut absolute_sum = 0.;
        for &(left, right, e) in group.iter() {
            let term = libm::scalbn(left, e - anchor) * right;
            sum += term;
            absolute_sum += term.abs();
        }
        if sum.abs() <= 8. * f64::EPSILON * absolute_sum {
            let mut exact = Expansion64::scalar(0.);
            for &(left, right, e) in group.iter() {
                let left = Expansion64::scalar(libm::scalbn(left, e - anchor));
                exact = exact.add(&left.mul(&Expansion64::scalar(right)));
            }
            sum = exact.estimate();
        }
        if sum < 0. {
            return Ok((0., 0));
        }
        if sum > 0. {
            // 若仍有第三项与组首相差 >512 位，前两项的非零余量已决定符号与有效精度。
            let (fraction, e) = libm::frexp(sum / (ray_length * normal_length));
            let power = anchor + e - ray_exp - normal_exp;
            return Ok(if power > 0 {
                (1., 0)
            } else {
                (fraction, power)
            });
        }
        pending = rest;
    }
    Ok((0., 0))
}

fn scaled_length(v: XYZ<f64>) -> Result<(f64, i32), PanelPowerError> {
    if !v.x.is_finite() || !v.y.is_finite() || !v.z.is_finite() {
        return Err(PanelPowerError::InvalidDirection);
    }
    let largest = v.x.abs().max(v.y.abs()).max(v.z.abs());
    if largest == 0. {
        return Err(PanelPowerError::InvalidDirection);
    }
    let (_, exponent) = libm::frexp(largest);
    let scaled = XYZ::new(
        libm::scalbn(v.x, -exponent),
        libm::scalbn(v.y, -exponent),
        libm::scalbn(v.z, -exponent),
    );
    Ok((scaled.length(), exponent))
}
