use super::{TorusIntersectionError as Error, TorusIntersectionOptions};
use crate::Ray;
use rcmg_core::XYZ;

/// 只按2的幂缩放；t0可近似，但系数中精确执行o+d*t0，因此不改变原始直线。
pub(super) struct ConditionedLine {
    pub original_origin: XYZ<f64>,
    pub center: XYZ<f64>,
    pub original_direction: XYZ<f64>,
    pub raw_axis: XYZ<f64>,
    pub major: f64,
    pub minor: f64,
    pub scale: f64,
    pub direction_scale: f64,
    pub parameter_origin: f64,
    pub parameter_scale: f64,
    pub direction_length: f64,
}

impl ConditionedLine {
    pub fn new(
        ray: &Ray,
        center: XYZ<f32>,
        axis: XYZ<f32>,
        major: f32,
        minor: f32,
        options: TorusIntersectionOptions,
    ) -> Result<Self, Error> {
        if ![
            options.parameter_tolerance,
            options.geometric_tolerance,
            options.value_tolerance,
        ]
        .into_iter()
        .all(|v| v.is_finite() && v > 0.0)
            || options.max_subdivisions == 0
        {
            return Err(Error::InvalidOptions);
        }
        if !finite(ray.origin) || !finite(ray.direction) {
            return Err(Error::InvalidRay);
        }
        if !finite(center)
            || !finite(axis)
            || ![major, minor].into_iter().all(|v| v.is_finite() && v > 0.0)
        {
            return Err(Error::InvalidTorus);
        }
        let original_direction = wide(ray.direction);
        let direction_length = original_direction.length();
        if direction_length == 0.0 {
            return Err(Error::InvalidRay);
        }
        let raw_axis = wide(axis);
        let axis_length = raw_axis.length();
        if axis_length == 0.0 {
            return Err(Error::InvalidTorus);
        }
        let original_origin = wide(ray.origin);
        let center = wide(center);
        let original_offset = original_origin - center;
        let direction = original_direction / direction_length;
        let parameter_origin = -original_offset.dot(direction) / direction_length;
        let radius = f64::from(major) + f64::from(minor);
        // 保留既有极薄特征范围拒绝，不能以同一个f32参数代表多个管壁根。
        let feature = f64::from(major.min(minor)) / radius;
        if feature * feature <= 64.0 * f64::EPSILON {
            return Err(Error::ConditioningLimit);
        }
        let scale = power_floor(radius);
        let direction_scale = power_floor(max_abs(original_direction));
        Ok(Self {
            original_origin,
            center,
            original_direction,
            raw_axis,
            major: f64::from(major) / scale,
            minor: f64::from(minor) / scale,
            scale,
            direction_scale,
            parameter_origin,
            parameter_scale: scale / direction_scale,
            direction_length,
        })
    }
}

pub(super) fn max_abs(value: XYZ<f64>) -> f64 {
    value.x.abs().max(value.y.abs()).max(value.z.abs())
}

/// 本模块输入来自有限f32，非零尺度必为正常f64；保留指数即可取得2的幂。
pub(super) fn power_floor(value: f64) -> f64 {
    f64::from_bits(value.to_bits() & (0x7ff_u64 << 52))
}

fn finite(point: XYZ<f32>) -> bool {
    [point.x, point.y, point.z].into_iter().all(f32::is_finite)
}

fn wide(point: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(point.x), f64::from(point.y), f64::from(point.z))
}
