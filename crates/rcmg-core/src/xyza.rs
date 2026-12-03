//! 三维坐标（16 字节对齐，泛型）

use crate::XYZ;
use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// 三维坐标（16 字节对齐，GPU/SIMD 优化）
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T, z: T, _padding: T]
/// ```
///
/// 总大小：16 字节（T=f32）或 32 字节（T=f64），对齐：16 字节
///
/// # 用途
///
/// - GPU 缓冲区（CUDA、OpenCL、WGSL）
/// - SIMD 计算（SSE、AVX、NEON）
/// - 物理引擎（批量计算）
///
/// # 与 XYZ 的区别
///
/// | 特性 | XYZ | XYZA |
/// |------|-----|------|
/// | 大小 | 12 字节 | 16 字节 |
/// | 对齐 | 4 字节 | 16 字节 |
/// | SIMD | ❌ | ✅ |
/// | GPU 友好 | ❌ | ✅ |
/// | 内存效率 | 高 | 低（浪费 33%）|
///
/// # 使用场景
///
/// - ✅ GPU 缓冲区
/// - ✅ SIMD 批量计算
/// - ✅ 物理引擎
/// - ❌ 点云存储（使用 XYZ）
/// - ❌ 网格顶点（使用 XYZ）
#[repr(C, align(16))]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct XYZA<T = f32> {
    /// X 坐标
    pub x: T,
    /// Y 坐标
    pub y: T,
    /// Z 坐标
    pub z: T,
    _padding: T,
}

impl<T: Scalar> XYZA<T> {
    /// 创建新坐标
    #[inline]
    pub fn new(x: T, y: T, z: T) -> Self {
        Self {
            x,
            y,
            z,
            _padding: T::zero(),
        }
    }

    /// 创建所有分量相同的坐标
    #[inline]
    pub fn splat(v: T) -> Self {
        Self {
            x: v,
            y: v,
            z: v,
            _padding: T::zero(),
        }
    }

    /// 点积
    #[inline]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// 长度的平方
    #[inline]
    pub fn length_squared(self) -> T {
        self.dot(self)
    }

    /// 最小值（逐分量）
    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::new(
            self.x.min(other.x),
            self.y.min(other.y),
            self.z.min(other.z),
        )
    }

    /// 最大值（逐分量）
    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::new(
            self.x.max(other.x),
            self.y.max(other.y),
            self.z.max(other.z),
        )
    }

    /// 限制在范围内（逐分量）
    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }

    /// 绝对值（逐分量）
    #[inline]
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs(), self.z.abs())
    }
}

// 浮点数专用方法
impl<T: FloatScalar> XYZA<T> {
    /// 叉积
    #[inline]
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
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
        Self::new(self.x / len, self.y / len, self.z / len)
    }

    /// 安全归一化
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        let len_sq = self.length_squared();
        let epsilon = T::from_f32(1e-10);
        if len_sq > epsilon {
            let len = len_sq.sqrt();
            Some(Self::new(self.x / len, self.y / len, self.z / len))
        } else {
            None
        }
    }

    /// 线性插值
    #[inline]
    pub fn lerp(self, other: Self, t: T) -> Self {
        self + (other - self) * t
    }

    /// 距离的平方
    #[inline]
    pub fn distance_squared(self, other: Self) -> T {
        (other - self).length_squared()
    }

    /// 距离
    #[inline]
    pub fn distance(self, other: Self) -> T {
        (other - self).length()
    }

    /// 反射向量
    #[inline]
    pub fn reflect(self, normal: Self) -> Self {
        let two = T::from_f32(2.0);
        self - normal * (self.dot(normal) * two)
    }
}

// 与 XYZ 的转换
impl<T: Scalar> From<XYZ<T>> for XYZA<T> {
    #[inline]
    fn from(xyz: XYZ<T>) -> Self {
        Self::new(xyz.x, xyz.y, xyz.z)
    }
}

impl<T: Scalar> From<XYZA<T>> for XYZ<T> {
    #[inline]
    fn from(xyza: XYZA<T>) -> Self {
        XYZ::new(xyza.x, xyza.y, xyza.z)
    }
}

// 算术运算符实现
impl<T: Scalar> Add for XYZA<T> {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl<T: Scalar> Sub for XYZA<T> {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl<T: Scalar> Mul<T> for XYZA<T> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self::new(self.x * scalar, self.y * scalar, self.z * scalar)
    }
}

impl<T: Scalar> Div<T> for XYZA<T> {
    type Output = Self;
    #[inline]
    fn div(self, scalar: T) -> Self {
        Self::new(self.x / scalar, self.y / scalar, self.z / scalar)
    }
}

impl<T: SignedScalar + Neg<Output = T>> Neg for XYZA<T> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

impl<T: Scalar> AddAssign for XYZA<T> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x = self.x + other.x;
        self.y = self.y + other.y;
        self.z = self.z + other.z;
    }
}

impl<T: Scalar> SubAssign for XYZA<T> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.x = self.x - other.x;
        self.y = self.y - other.y;
        self.z = self.z - other.z;
    }
}

impl<T: Scalar> MulAssign<T> for XYZA<T> {
    #[inline]
    fn mul_assign(&mut self, scalar: T) {
        self.x = self.x * scalar;
        self.y = self.y * scalar;
        self.z = self.z * scalar;
    }
}

impl<T: Scalar> DivAssign<T> for XYZA<T> {
    #[inline]
    fn div_assign(&mut self, scalar: T) {
        self.x = self.x / scalar;
        self.y = self.y / scalar;
        self.z = self.z / scalar;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_size_and_alignment() {
        assert_eq!(core::mem::size_of::<XYZA>(), 16);
        assert_eq!(core::mem::align_of::<XYZA>(), 16);
    }

    #[test]
    fn test_new() {
        let xyza = XYZA::new(1.0, 2.0, 3.0);
        assert_eq!(xyza.x, 1.0);
        assert_eq!(xyza.y, 2.0);
        assert_eq!(xyza.z, 3.0);
    }

    #[test]
    fn test_dot() {
        let a = XYZA::new(1.0, 2.0, 3.0);
        let b = XYZA::new(4.0, 5.0, 6.0);
        assert_eq!(a.dot(b), 32.0);
    }

    #[test]
    fn test_cross() {
        let a = XYZA::new(1.0, 0.0, 0.0);
        let b = XYZA::new(0.0, 1.0, 0.0);
        assert_eq!(b.cross(a), XYZA::new(0.0, 0.0, -1.0));
    }

    #[test]
    fn test_conversion() {
        let xyz = XYZ::new(1.0, 2.0, 3.0);
        let xyza = XYZA::from(xyz);
        assert_eq!(xyza.x, 1.0);
        assert_eq!(xyza.y, 2.0);
        assert_eq!(xyza.z, 3.0);

        let xyz2: XYZ = xyza.into();
        assert_eq!(xyz2, xyz);
    }

    #[test]
    fn test_f64() {
        let a = XYZA::<f64>::new(1.0, 2.0, 3.0);
        let b = XYZA::<f64>::new(4.0, 5.0, 6.0);
        assert_eq!(a.dot(b), 32.0);
    }
}
