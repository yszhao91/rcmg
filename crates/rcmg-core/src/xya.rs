//! 二维坐标（16 字节对齐，泛型）

use crate::XY;
use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// 二维坐标（16 字节对齐，GPU/SIMD 优化）
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T, _padding: [T; 2]]
/// ```
///
/// 总大小：16 字节（T=f32）或 32 字节（T=f64），对齐：16 字节
///
/// # 用途
///
/// - GPU 缓冲区（CUDA、OpenCL、WGSL）
/// - SIMD 计算（SSE、AVX、NEON）
/// - 批量计算优化
///
/// # 与 XY 的区别
///
/// | 特性 | XY | XYA |
/// |------|-----|-----|
/// | 大小 | 8 字节 | 16 字节 |
/// | 对齐 | 4 字节 | 16 字节 |
/// | SIMD | ❌ | ✅ |
/// | GPU 友好 | ❌ | ✅ |
/// | 内存效率 | 高 | 低 |
#[repr(C, align(16))]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct XYA<T = f32> {
    /// X 坐标
    pub x: T,
    /// Y 坐标
    pub y: T,
    _padding: [T; 2],
}

impl<T: Scalar> XYA<T> {
    /// 创建新坐标
    #[inline]
    pub fn new(x: T, y: T) -> Self {
        Self {
            x,
            y,
            _padding: [T::zero(); 2],
        }
    }

    /// 创建所有分量相同的坐标
    #[inline]
    pub fn splat(v: T) -> Self {
        Self {
            x: v,
            y: v,
            _padding: [T::zero(); 2],
        }
    }

    /// 点积
    #[inline]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y
    }

    /// 长度的平方
    #[inline]
    pub fn length_squared(self) -> T {
        self.dot(self)
    }

    /// 最小值（逐分量）
    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    /// 最大值（逐分量）
    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }

    /// 限制在范围内（逐分量）
    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }

    /// 绝对值（逐分量）
    #[inline]
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs())
    }
}

// 浮点数专用方法
impl<T: FloatScalar> XYA<T> {
    /// 2D 叉积
    #[inline]
    pub fn cross(self, other: Self) -> T {
        self.x * other.y - self.y * other.x
    }

    /// 长度
    #[inline]
    pub fn length(self) -> T {
        self.length_squared().sqrt()
    }

    /// 归一化
    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        Self::new(self.x / len, self.y / len)
    }

    /// 安全归一化
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        let len_sq = self.length_squared();
        let epsilon = T::from_f32(1e-10);
        if len_sq > epsilon {
            let len = len_sq.sqrt();
            Some(Self::new(self.x / len, self.y / len))
        } else {
            None
        }
    }

    /// 线性插值
    #[inline]
    pub fn lerp(self, other: Self, t: T) -> Self {
        self + (other - self) * t
    }
}

// 与 XY 的转换
impl<T: Scalar> From<XY<T>> for XYA<T> {
    #[inline]
    fn from(xy: XY<T>) -> Self {
        Self::new(xy.x, xy.y)
    }
}

impl<T: Scalar> From<XYA<T>> for XY<T> {
    #[inline]
    fn from(xya: XYA<T>) -> Self {
        XY::new(xya.x, xya.y)
    }
}

// 算术运算符实现
impl<T: Scalar> Add for XYA<T> {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl<T: Scalar> Sub for XYA<T> {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl<T: Scalar> Mul<T> for XYA<T> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self::new(self.x * scalar, self.y * scalar)
    }
}

impl<T: Scalar> Div<T> for XYA<T> {
    type Output = Self;
    #[inline]
    fn div(self, scalar: T) -> Self {
        Self::new(self.x / scalar, self.y / scalar)
    }
}

impl<T: SignedScalar + Neg<Output = T>> Neg for XYA<T> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl<T: Scalar> AddAssign for XYA<T> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x = self.x + other.x;
        self.y = self.y + other.y;
    }
}

impl<T: Scalar> SubAssign for XYA<T> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.x = self.x - other.x;
        self.y = self.y - other.y;
    }
}

impl<T: Scalar> MulAssign<T> for XYA<T> {
    #[inline]
    fn mul_assign(&mut self, scalar: T) {
        self.x = self.x * scalar;
        self.y = self.y * scalar;
    }
}

impl<T: Scalar> DivAssign<T> for XYA<T> {
    #[inline]
    fn div_assign(&mut self, scalar: T) {
        self.x = self.x / scalar;
        self.y = self.y / scalar;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_size_and_alignment() {
        assert_eq!(core::mem::size_of::<XYA>(), 16);
        assert_eq!(core::mem::align_of::<XYA>(), 16);
    }

    #[test]
    fn test_new() {
        let xya = XYA::new(1.0, 2.0);
        assert_eq!(xya.x, 1.0);
        assert_eq!(xya.y, 2.0);
    }

    #[test]
    fn test_dot() {
        let a = XYA::new(1.0, 2.0);
        let b = XYA::new(3.0, 4.0);
        assert_eq!(a.dot(b), 11.0);
    }

    #[test]
    fn test_cross() {
        let a = XYA::new(1.0, 0.0);
        let b = XYA::new(0.0, 1.0);
        assert_eq!(a.cross(b), 1.0);
    }

    #[test]
    fn test_conversion() {
        let xy = XY::new(1.0, 2.0);
        let xya = XYA::from(xy);
        assert_eq!(xya.x, 1.0);
        assert_eq!(xya.y, 2.0);

        let xy2: XY = xya.into();
        assert_eq!(xy2, xy);
    }

    #[test]
    fn test_f64() {
        let a = XYA::<f64>::new(1.0, 2.0);
        let b = XYA::<f64>::new(3.0, 4.0);
        assert_eq!(a.dot(b), 11.0);
    }
}
