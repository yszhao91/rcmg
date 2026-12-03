//! 原解析曲面直接提供求值/导数；不再只在测试内安装同名适配。
use super::Surface;
use crate::{PlaneSurface, SphericalSurface};
use rcmg_core::{FloatScalar, XYZ};

/// 默认平面查询范围是原生参数的单位方形；无限平面须由调用方提供有限窗口。
impl<T: FloatScalar> Surface<T> for PlaneSurface<T> {
    fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        self.evaluate(u, v)
    }
    fn normal(&self, u: T, v: T) -> XYZ<T> {
        self.normal(u, v)
    }
    fn derivative_u(&self, u: T, v: T) -> XYZ<T> {
        self.derivative_u(u, v)
    }
    fn derivative_v(&self, u: T, v: T) -> XYZ<T> {
        self.derivative_v(u, v)
    }
}

impl<T: FloatScalar> Surface<T> for SphericalSurface<T> {
    fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        self.evaluate(u, v)
    }
    fn normal(&self, u: T, v: T) -> XYZ<T> {
        self.normal(u, v)
    }
    fn derivative_u(&self, u: T, v: T) -> XYZ<T> {
        self.derivative_u(u, v)
    }
    fn derivative_v(&self, u: T, v: T) -> XYZ<T> {
        self.derivative_v(u, v)
    }
    fn parameter_range(&self) -> ((T, T), (T, T)) {
        let pi = T::zero().acos() * T::from_f32(2.0);
        let half = pi / T::from_f32(2.0);
        ((T::zero(), pi + pi), (T::zero() - half, half))
    }
}
