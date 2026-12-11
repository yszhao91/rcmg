//! 只消费完整区间证书；采样点不能用于排除曲线。
use super::types::CurveIntersectionError;
use crate::operations::Curve;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_scalar::Interval64;

pub(super) type Bounds = (XYZ<f64>, XYZ<f64>);

pub(super) fn checked<T: FloatScalar>(
    curve: &dyn Curve<T>,
    range: (T, T),
) -> Result<Option<Bounds>, CurveIntersectionError> {
    let Some(bounds) = curve.conservative_bounds(range) else {
        return Ok(None);
    };
    if coordinates(bounds.0)
        .into_iter()
        .zip(coordinates(bounds.1))
        .any(|(low, high)| !low.is_finite() || !high.is_finite() || low > high)
    {
        return Err(CurveIntersectionError::InvalidBounds);
    }
    Ok(Some(bounds))
}

/// 真实交点必在两个保守盒的交集中；不以样点或局部残差排除其它区域。
pub(super) fn overlap(first: Bounds, second: Bounds) -> Option<Bounds> {
    let low = XYZ::new(
        first.0.x.max(second.0.x),
        first.0.y.max(second.0.y),
        first.0.z.max(second.0.z),
    );
    let high = XYZ::new(
        first.1.x.min(second.1.x),
        first.1.y.min(second.1.y),
        first.1.z.min(second.1.z),
    );
    (low.x <= high.x && low.y <= high.y && low.z <= high.z).then_some((low, high))
}

/// 界内每一点到已发布点的距离都有向外上界；这只认证空间分辨率，不认证根唯一。
pub(super) fn covered<T: FloatScalar + Into<f64>>(
    bounds: Bounds,
    point: XYZ<T>,
    tolerance: f64,
) -> bool {
    let candidate = [point.x.into(), point.y.into(), point.z.into()];
    let mut distance_squared = Interval64::point(0.0).expect("固定有限数");
    for ((low, high), coordinate) in coordinates(bounds.0)
        .into_iter()
        .zip(coordinates(bounds.1))
        .zip(candidate)
    {
        let Ok(interval) = Interval64::new(low, high) else {
            return false;
        };
        let Ok(center) = Interval64::point(coordinate) else {
            return false;
        };
        distance_squared = distance_squared + (interval - center).square();
    }
    let Ok(radius) = Interval64::point(tolerance) else {
        return false;
    };
    distance_squared.upper() <= radius.square().lower()
}

pub(super) fn extent(bounds: Bounds) -> f64 {
    coordinates(bounds.0)
        .into_iter()
        .zip(coordinates(bounds.1))
        .map(|(low, high)| high - low)
        .fold(0.0, f64::max)
}

fn coordinates(point: XYZ<f64>) -> [f64; 3] {
    [point.x, point.y, point.z]
}

/// 原生点的零宽保守盒；原生f32可无损提升，不窄化f64。
pub(super) fn point<T: FloatScalar>(point: XYZ<T>) -> Bounds {
    let p = XYZ::new(point.x.value(), point.y.value(), point.z.value());
    (p, p)
}
