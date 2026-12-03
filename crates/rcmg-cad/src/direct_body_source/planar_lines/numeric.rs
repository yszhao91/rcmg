//! 原Line证书数值资格的唯一实现；不生成几何、不决定业务身份。
use super::{Error, Projection};
use rcmg_core::XYZ;
use rcmg_geometry::point_distance::{
    PointDistanceRelation, classify_interval_point_distance, line_point_interval_f32,
};
use rcmg_scalar::{Expansion64 as Exact, Interval64};
pub(in crate::direct_body_source) fn scalar(value: f32) -> Interval64 {
    Interval64::point(f64::from(value)).expect("调用前已验证有限f32")
}

pub(in crate::direct_body_source) fn within(
    interval: [Interval64; 3],
    point: XYZ<f32>,
    limit: f32,
) -> Result<(), Error> {
    match classify_interval_point_distance(interval, point, limit) {
        Ok(PointDistanceRelation::Within) => Ok(()),
        _ => Err(Error::UncertifiedJunction),
    }
}

fn native<P: Projection>(
    projection: &P,
    id: usize,
    alpha: Interval64,
    round_parameter: impl FnOnce([f32; 2]) -> Result<f32, Error>,
) -> Result<(f32, [XYZ<f32>; 2], Interval64), Error> {
    let source = projection.line(id)?;
    let range = source.range;
    let support = source.support;
    let native = if alpha.lower() == alpha.upper() && alpha.lower() == 0. {
        scalar(range[0])
    } else if alpha.lower() == alpha.upper() && alpha.lower() == 1. {
        scalar(range[1])
    } else {
        scalar(range[0]) + (scalar(range[1]) - scalar(range[0])) * alpha
    };
    let a = native.lower() as f32;
    let b = native.upper() as f32;
    if !a.is_finite() || !b.is_finite() {
        return Err(Error::UncertifiedJunction);
    }
    // 区间跨存储中点不代表无合法参数；原曲线对的公共精确证书负责裁决，不能取中点猜。
    let stored = if a.to_bits() == b.to_bits() {
        a
    } else {
        let value = round_parameter(range)?;
        if value.to_bits() != a.to_bits() && value.to_bits() != b.to_bits() {
            return Err(Error::UncertifiedJunction);
        }
        value
    };
    Ok((stored, support, native))
}

pub(in crate::direct_body_source) fn support<P: Projection>(
    projection: &P,
    id: usize,
    alpha: Interval64,
    round_parameter: impl FnOnce([f32; 2]) -> Result<f32, Error>,
    point: XYZ<f32>,
    vertex: Option<P::Key>,
    tolerance: f32,
) -> Result<f32, Error> {
    let (parameter, line, true_parameter) = native(projection, id, alpha, round_parameter)?;
    let limit = match vertex {
        Some(key) => tolerance.min(projection.pinned(key)?.tolerance),
        None => tolerance,
    };
    let actual = line_point_interval_f32(line[0], line[1], scalar(parameter))
        .map_err(|_| Error::UncertifiedJunction)?;
    let exact = line_point_interval_f32(line[0], line[1], true_parameter)
        .map_err(|_| Error::UncertifiedJunction)?;
    // 原零容差/精确端点合同保旧：只有原Expansion等式确证的点才可走此快路。
    if limit == 0.
        && alpha.lower() == alpha.upper()
        && affine(line[0].x, line[1].x, parameter, point.x)
        && affine(line[0].y, line[1].y, parameter, point.y)
        && affine(line[0].z, line[1].z, parameter, point.z)
    {
        return Ok(parameter);
    }
    within(actual, point, limit)?;
    within(exact, point, limit)?;
    Ok(parameter)
}

// 只认证领域传来的f32仿射等式，不生成参数/求交：f32精确升f64后，差/乘积
// 指数在[-298,257]内，远离f64下溢/上溢与Splitter溢出；复用原Expansion64核。
pub(in crate::direct_body_source) fn affine(a: f32, b: f32, t: f32, actual: f32) -> bool {
    [a, b, t, actual].into_iter().all(f32::is_finite)
        && Exact::scalar(f64::from(a))
            .add(&Exact::difference(f64::from(b), f64::from(a)).mul(&Exact::scalar(f64::from(t))))
            .sub(&Exact::scalar(f64::from(actual)))
            .sign()
            == 0
}
