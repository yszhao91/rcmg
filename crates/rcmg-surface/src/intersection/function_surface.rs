//! 有限参数闭包适配；导数复用 Surface 的域内差分，不设独立求解器。
use super::{IntersectionError, Surface, numeric};
use rcmg_core::{FloatScalar, XYZ};

/// 具有显式有限原生域的参数求值闭包。
pub struct FunctionSurface<T: FloatScalar, F> {
    evaluate: F,
    domain: ((T, T), (T, T)),
}
impl<T: FloatScalar, F: Fn(T, T) -> XYZ<T>> FunctionSurface<T, F> {
    /// 域必须有限且严格递增；构造不调用几何求值。
    pub fn new(evaluate: F, domain: (T, T, T, T)) -> Result<Self, IntersectionError> {
        let ranges = ((domain.0, domain.1), (domain.2, domain.3));
        if !numeric::valid_range(ranges.0) || !numeric::valid_range(ranges.1) {
            return Err(IntersectionError::InvalidInput);
        }
        Ok(Self {
            evaluate,
            domain: ranges,
        })
    }
}
impl<T: FloatScalar, F: Fn(T, T) -> XYZ<T>> Surface<T> for FunctionSurface<T, F> {
    fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        (self.evaluate)(u, v)
    }
    fn normal(&self, u: T, v: T) -> XYZ<T> {
        self.derivative_u(u, v)
            .cross(self.derivative_v(u, v))
            .normalize()
    }
    fn parameter_range(&self) -> ((T, T), (T, T)) {
        self.domain
    }
}
