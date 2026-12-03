//! 平面圆渐开线。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

use crate::operations::Curve;
use crate::scalar::is_finite;

/// 渐开线构造或查询错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvoluteError {
    /// 基圆半径不是有限正数。
    InvalidBaseRadius,
    /// 参数域不是有限的非降区间。
    InvalidParameterRange,
    /// 查询半径位于基圆内部或不是有限值。
    RadiusInsideBaseCircle,
    /// 离散采样至少需要两个点。
    InsufficientSamples,
}

impl core::fmt::Display for InvoluteError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidBaseRadius => write!(formatter, "渐开线基圆半径必须是有限正数"),
            Self::InvalidParameterRange => {
                write!(formatter, "渐开线参数域必须是有限的非降区间")
            }
            Self::RadiusInsideBaseCircle => write!(formatter, "目标半径不能位于渐开线基圆内部"),
            Self::InsufficientSamples => write!(formatter, "渐开线离散采样至少需要两个点"),
        }
    }
}

impl core::error::Error for InvoluteError {}

/// 以原点为基圆圆心、从正 X 轴展开的有界平面圆渐开线。
///
/// 参数 `t` 是展开角。解析表达式为：
/// `x = rb * (cos(t) + t * sin(t))`，
/// `y = rb * (sin(t) - t * cos(t))`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Involute<T: FloatScalar> {
    base_radius: T,
    start_parameter: T,
    end_parameter: T,
}

impl<T: FloatScalar> Involute<T> {
    /// 从基圆半径和非负参数域构造渐开线。
    pub fn new(
        base_radius: T,
        start_parameter: T,
        end_parameter: T,
    ) -> Result<Self, InvoluteError> {
        if !is_finite(base_radius) || base_radius <= T::ZERO {
            return Err(InvoluteError::InvalidBaseRadius);
        }
        if !is_finite(start_parameter)
            || !is_finite(end_parameter)
            || start_parameter < T::ZERO
            || end_parameter < start_parameter
        {
            return Err(InvoluteError::InvalidParameterRange);
        }
        Ok(Self {
            base_radius,
            start_parameter,
            end_parameter,
        })
    }

    /// 从基圆、起始半径和终止半径构造渐开线。
    pub fn from_radii(
        base_radius: T,
        start_radius: T,
        end_radius: T,
    ) -> Result<Self, InvoluteError> {
        if !is_finite(base_radius) || base_radius <= T::ZERO {
            return Err(InvoluteError::InvalidBaseRadius);
        }
        let start = parameter_at_radius(base_radius, start_radius)?;
        let end = parameter_at_radius(base_radius, end_radius)?;
        Self::new(base_radius, start, end)
    }

    /// 基圆半径。
    pub fn base_radius(&self) -> T {
        self.base_radius
    }

    /// 在参数处计算解析一阶导数。
    pub fn derivative_at(&self, parameter: T) -> XYZ<T> {
        let (sine, cosine) = parameter.sin_cos();
        XYZ::new(
            self.base_radius * parameter * cosine,
            self.base_radius * parameter * sine,
            T::ZERO,
        )
    }

    /// 在参数处计算解析二阶导数。
    pub fn second_derivative_at(&self, parameter: T) -> XYZ<T> {
        let (sine, cosine) = parameter.sin_cos();
        XYZ::new(
            self.base_radius * (cosine - parameter * sine),
            self.base_radius * (sine + parameter * cosine),
            T::ZERO,
        )
    }

    /// 返回指定参数点到基圆圆心的半径。
    pub fn radius_at(&self, parameter: T) -> T {
        self.base_radius * (T::ONE + parameter * parameter).sqrt()
    }

    /// 返回指定半径对应的非负展开参数。
    pub fn parameter_at_radius(&self, radius: T) -> Result<T, InvoluteError> {
        parameter_at_radius(self.base_radius, radius)
    }

    /// 返回参数处的曲率；基圆起点取正无穷的极限语义。
    pub fn curvature_at(&self, parameter: T) -> T {
        if parameter == T::ZERO {
            T::from_f32(f32::INFINITY)
        } else {
            T::ONE / (self.base_radius * parameter.abs())
        }
    }

    /// 返回当前有界渐开线的解析弧长。
    pub fn arc_length(&self) -> T {
        let half = T::from_f32(0.5);
        self.base_radius
            * half
            * (self.end_parameter * self.end_parameter
                - self.start_parameter * self.start_parameter)
    }

    /// 按参数均匀离散当前参数域，包含两个端点。
    pub fn sample(&self, sample_count: usize) -> Result<Vec<XYZ<T>>, InvoluteError> {
        if sample_count < 2 {
            return Err(InvoluteError::InsufficientSamples);
        }
        let denominator = T::from_f32((sample_count - 1) as f32);
        let step = (self.end_parameter - self.start_parameter) / denominator;
        Ok((0..sample_count)
            .map(|index| self.evaluate(self.start_parameter + step * T::from_f32(index as f32)))
            .collect())
    }
}

impl<T: FloatScalar> Curve<T> for Involute<T> {
    fn evaluate(&self, parameter: T) -> XYZ<T> {
        let (sine, cosine) = parameter.sin_cos();
        XYZ::new(
            self.base_radius * (cosine + parameter * sine),
            self.base_radius * (sine - parameter * cosine),
            T::ZERO,
        )
    }

    fn tangent(&self, parameter: T) -> XYZ<T> {
        let (sine, cosine) = parameter.sin_cos();
        XYZ::new(cosine, sine, T::ZERO)
    }

    fn derivative(&self, parameter: T) -> XYZ<T> {
        self.derivative_at(parameter)
    }

    fn parameter_range(&self) -> (T, T) {
        (self.start_parameter, self.end_parameter)
    }
}

fn parameter_at_radius<T: FloatScalar>(base_radius: T, radius: T) -> Result<T, InvoluteError> {
    if !is_finite(radius) || radius < base_radius {
        return Err(InvoluteError::RadiusInsideBaseCircle);
    }
    let ratio = radius / base_radius;
    Ok((ratio * ratio - T::ONE).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1.0e-10,
            "{actual} != {expected}"
        );
    }

    #[test]
    fn base_point_and_pitch_radius_are_analytic() {
        let pressure_angle = 20.0_f64.to_radians();
        let pitch_radius = 15.0;
        let base_radius = pitch_radius * pressure_angle.cos();
        let parameter = pressure_angle.tan();
        let curve = Involute::new(base_radius, 0.0, parameter).unwrap();

        let base = curve.evaluate(0.0);
        close(base.x, base_radius);
        close(base.y, 0.0);
        close(curve.radius_at(parameter), pitch_radius);
        close(curve.parameter_at_radius(pitch_radius).unwrap(), parameter);
    }

    #[test]
    fn derivative_tangent_length_and_sampling_are_consistent() {
        let curve = Involute::new(12.0_f64, 0.0, 0.8).unwrap();
        let derivative = curve.derivative_at(0.5);
        close(derivative.length(), 6.0);
        close(curve.tangent(0.5).length(), 1.0);
        close(curve.arc_length(), 3.84);

        let samples = curve.sample(9).unwrap();
        assert_eq!(samples.len(), 9);
        assert_eq!(samples[0], curve.evaluate(0.0));
        assert_eq!(samples[8], curve.evaluate(0.8));
    }

    #[test]
    fn rejects_invalid_domains_and_radii() {
        assert_eq!(
            Involute::new(0.0_f64, 0.0, 1.0),
            Err(InvoluteError::InvalidBaseRadius)
        );
        assert_eq!(
            Involute::new(1.0_f64, 1.0, 0.0),
            Err(InvoluteError::InvalidParameterRange)
        );
        let curve = Involute::new(10.0_f64, 0.0, 1.0).unwrap();
        assert_eq!(
            curve.parameter_at_radius(9.0),
            Err(InvoluteError::RadiusInsideBaseCircle)
        );
        assert_eq!(curve.sample(1), Err(InvoluteError::InsufficientSamples));
    }
}
