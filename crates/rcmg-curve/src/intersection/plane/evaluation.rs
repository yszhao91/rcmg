//! 借原Plane及Scalar向外界验证有符号投影，来源系数不按显示法向重写。
use super::super::{bounds::Bounds, types::CurveIntersectionError};
use crate::scalar::is_finite;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_geometry::Plane;
use rcmg_scalar::Interval64;

pub(super) struct PlaneEvaluation {
    origin: [f64; 3],
    normal: [Interval64; 3],
    direction: XYZ<f64>,
}
impl PlaneEvaluation {
    pub(super) fn new<T: FloatScalar>(plane: &Plane<T>) -> Result<Self, CurveIntersectionError> {
        if [
            plane.origin.x,
            plane.origin.y,
            plane.origin.z,
            plane.normal.x,
            plane.normal.y,
            plane.normal.z,
        ]
        .into_iter()
        .any(|x| !is_finite(x))
        {
            return Err(CurveIntersectionError::InvalidInput);
        }
        let normal = [
            plane.normal.x.value(),
            plane.normal.y.value(),
            plane.normal.z.value(),
        ];
        let scale = normal.into_iter().map(f64::abs).fold(0., f64::max);
        if scale == 0. {
            return Err(CurveIntersectionError::InvalidInput);
        }
        let direction = XYZ::new(normal[0], normal[1], normal[2])
            .try_normalize()
            .ok_or(CurveIntersectionError::InvalidInput)?;
        let denominator = point(scale);
        // 系数/max分量的区间含精确原方向；极端下溢导致宽界时保留未知，不改平面。
        let normal = normal.map(|x| point(x).div_outward(denominator).expect("有限正尺度"));
        Ok(Self {
            origin: [
                plane.origin.x.value(),
                plane.origin.y.value(),
                plane.origin.z.value(),
            ],
            normal,
            direction,
        })
    }
    pub(super) fn transverse<T: FloatScalar>(
        &self,
        derivative: XYZ<T>,
    ) -> Result<bool, CurveIntersectionError> {
        if [derivative.x, derivative.y, derivative.z]
            .into_iter()
            .any(|x| !is_finite(x))
        {
            return Err(CurveIntersectionError::NonFiniteEvaluation);
        }
        // 只作原交点类型的局部切向估计，不能作为重根/重合认证。
        let tangent = XYZ::new(
            derivative.x.value(),
            derivative.y.value(),
            derivative.z.value(),
        )
        .try_normalize();
        Ok(tangent.is_some_and(|v| v.dot(self.direction).abs() > 0.01))
    }
    pub(super) fn project(&self, bounds: Bounds) -> Interval64 {
        let low = [bounds.0.x, bounds.0.y, bounds.0.z];
        let high = [bounds.1.x, bounds.1.y, bounds.1.z];
        let mut total = point(0.);
        for i in 0..3 {
            total = total
                + (Interval64::new(low[i], high[i]).expect("已验盒") - point(self.origin[i]))
                    * self.normal[i];
        }
        total
    }
    pub(super) fn at<T: FloatScalar>(
        &self,
        p: XYZ<T>,
    ) -> Result<Interval64, CurveIntersectionError> {
        if [p.x, p.y, p.z].into_iter().any(|x| !is_finite(x)) {
            return Err(CurveIntersectionError::NonFiniteEvaluation);
        }
        Ok(self.project(super::super::bounds::point(p)))
    }
}
fn point(x: f64) -> Interval64 {
    Interval64::point(x).expect("有限原坐标")
}
/// |dot/max(n)|不大于m容差是实际垂直残差不大于容差的充分条件。
pub(super) fn within(value: Interval64, tolerance: f64) -> bool {
    value.lower() >= -tolerance && value.upper() <= tolerance
}
pub(super) fn sign(value: Interval64) -> i8 {
    if value.lower() > 0. {
        1
    } else if value.upper() < 0. {
        -1
    } else {
        0
    }
}
