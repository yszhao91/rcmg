//! 近似相等比较
//!
//! 提供基于容差的浮点数比较功能。

/// 近似相等比较 trait
///
/// 用于浮点数的容差比较，避免直接使用 `==` 比较浮点数。
///
/// # 示例
///
/// ```
/// use rcmg_scalar::ApproxEq;
///
/// let a = 0.1 + 0.2;
/// let b = 0.3;
/// assert!(a.approx_eq(&b, 1e-10));
/// ```
pub trait ApproxEq<Rhs = Self> {
    /// 判断两个值是否在给定容差内相等
    ///
    /// # 参数
    /// - `other`: 要比较的另一个值
    /// - `tolerance`: 容差（绝对误差）
    fn approx_eq(&self, other: &Rhs, tolerance: f64) -> bool;

    /// 判断两个值是否在相对容差内相等
    ///
    /// # 参数
    /// - `other`: 要比较的另一个值
    /// - `relative_tolerance`: 相对容差
    fn approx_eq_relative(&self, other: &Rhs, relative_tolerance: f64) -> bool;

    /// 使用默认容差判断是否相等（1e-10）
    fn approx_eq_default(&self, other: &Rhs) -> bool {
        self.approx_eq(other, 1e-10)
    }
}

impl ApproxEq for f32 {
    #[inline]
    fn approx_eq(&self, other: &Self, tolerance: f64) -> bool {
        (self - other).abs() < tolerance as f32
    }

    #[inline]
    fn approx_eq_relative(&self, other: &Self, relative_tolerance: f64) -> bool {
        let abs_diff = (self - other).abs();
        let max_abs = self.abs().max(other.abs());
        abs_diff <= (max_abs * relative_tolerance as f32)
    }
}

impl ApproxEq for f64 {
    #[inline]
    fn approx_eq(&self, other: &Self, tolerance: f64) -> bool {
        (self - other).abs() < tolerance
    }

    #[inline]
    fn approx_eq_relative(&self, other: &Self, relative_tolerance: f64) -> bool {
        let abs_diff = (self - other).abs();
        let max_abs = self.abs().max(other.abs());
        abs_diff <= max_abs * relative_tolerance
    }
}

/// 判断浮点数是否接近零
///
/// # 示例
///
/// ```
/// use rcmg_scalar::is_zero;
///
/// assert!(is_zero(1e-11, 1e-10));
/// assert!(!is_zero(1e-9, 1e-10));
/// ```
#[inline]
pub fn is_zero(value: f64, tolerance: f64) -> bool {
    value.abs() < tolerance
}

/// 判断浮点数是否接近零（使用默认容差 1e-10）
///
/// # 示例
///
/// ```
/// use rcmg_scalar::is_zero_default;
///
/// assert!(is_zero_default(1e-11));
/// assert!(!is_zero_default(1e-9));
/// ```
#[inline]
pub fn is_zero_default(value: f64) -> bool {
    is_zero(value, 1e-10)
}

/// 将值限制在指定范围内
///
/// # 示例
///
/// ```
/// use rcmg_scalar::clamp;
///
/// assert_eq!(clamp(5.0, 0.0, 10.0), 5.0);
/// assert_eq!(clamp(-5.0, 0.0, 10.0), 0.0);
/// assert_eq!(clamp(15.0, 0.0, 10.0), 10.0);
/// ```
#[inline]
pub fn clamp<T: PartialOrd>(value: T, min: T, max: T) -> T {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// 线性插值
///
/// 计算 `a + t * (b - a)`，其中 `t` 在 [0, 1] 范围内。
///
/// # 示例
///
/// ```
/// use rcmg_scalar::lerp;
///
/// assert_eq!(lerp(0.0, 10.0, 0.5), 5.0);
/// assert_eq!(lerp(0.0, 10.0, 0.0), 0.0);
/// assert_eq!(lerp(0.0, 10.0, 1.0), 10.0);
/// ```
#[inline]
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + t * (b - a)
}

/// 反向线性插值
///
/// 给定值 `value` 在 `[a, b]` 范围内的位置，返回对应的参数 `t`。
///
/// # 示例
///
/// ```
/// use rcmg_scalar::inverse_lerp;
///
/// assert!((inverse_lerp(0.0, 10.0, 5.0) - 0.5).abs() < 1e-10);
/// ```
#[inline]
pub fn inverse_lerp(a: f64, b: f64, value: f64) -> f64 {
    if (b - a).abs() < 1e-10 {
        0.0
    } else {
        (value - a) / (b - a)
    }
}

/// 将值从一个范围映射到另一个范围
///
/// # 示例
///
/// ```
/// use rcmg_scalar::remap;
///
/// // 将 5.0 从 [0, 10] 映射到 [0, 100]
/// assert_eq!(remap(5.0, 0.0, 10.0, 0.0, 100.0), 50.0);
/// ```
#[inline]
pub fn remap(value: f64, from_min: f64, from_max: f64, to_min: f64, to_max: f64) -> f64 {
    let t = inverse_lerp(from_min, from_max, value);
    lerp(to_min, to_max, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approx_eq() {
        let a = 0.1 + 0.2;
        let b = 0.3;
        assert!(a.approx_eq(&b, 1e-10));
        assert!(!a.approx_eq(&b, 1e-20));
    }

    #[test]
    fn test_approx_eq_relative() {
        let a = 1000.0;
        let b = 1000.1;
        assert!(a.approx_eq_relative(&b, 1e-3));
        assert!(!a.approx_eq_relative(&b, 1e-5));
    }

    #[test]
    fn test_approx_eq_default() {
        let a = 1.0 + 1e-11;
        let b = 1.0;
        assert!(a.approx_eq_default(&b));
    }

    #[test]
    fn test_is_zero() {
        assert!(is_zero(1e-11, 1e-10));
        assert!(!is_zero(1e-9, 1e-10));
    }

    #[test]
    fn test_is_zero_default() {
        assert!(is_zero_default(1e-11));
        assert!(!is_zero_default(1e-9));
    }

    #[test]
    fn test_clamp() {
        assert_eq!(clamp(5.0, 0.0, 10.0), 5.0);
        assert_eq!(clamp(-5.0, 0.0, 10.0), 0.0);
        assert_eq!(clamp(15.0, 0.0, 10.0), 10.0);
    }

    #[test]
    fn test_lerp() {
        assert_eq!(lerp(0.0, 10.0, 0.5), 5.0);
        assert_eq!(lerp(0.0, 10.0, 0.0), 0.0);
        assert_eq!(lerp(0.0, 10.0, 1.0), 10.0);
    }

    #[test]
    fn test_inverse_lerp() {
        assert!((inverse_lerp(0.0, 10.0, 5.0) - 0.5).abs() < 1e-10);
        assert!((inverse_lerp(0.0, 10.0, 0.0) - 0.0).abs() < 1e-10);
        assert!((inverse_lerp(0.0, 10.0, 10.0) - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_remap() {
        assert_eq!(remap(5.0, 0.0, 10.0, 0.0, 100.0), 50.0);
        assert_eq!(remap(0.0, 0.0, 10.0, 0.0, 100.0), 0.0);
        assert_eq!(remap(10.0, 0.0, 10.0, 0.0, 100.0), 100.0);
    }

    #[test]
    fn test_f32_approx_eq() {
        let a = 0.1_f32 + 0.2_f32;
        let b = 0.3_f32;
        assert!(a.approx_eq(&b, 1e-6));
    }
}
