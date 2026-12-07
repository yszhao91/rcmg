//! 基础代数按所需运算约束，不强迫所有标量Copy。
use super::XYZ;
use core::ops::{Add, Div, Mul, Neg, Sub};
// 算术运算符实现
impl<T: Add<Output = T>> Add for XYZ<T> {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl<T: Sub<Output = T>> Sub for XYZ<T> {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

// 逐分量乘法（Vec3 * Vec3）
impl<T: Mul<Output = T>> Mul for XYZ<T> {
    type Output = Self;
    #[inline]
    fn mul(self, other: Self) -> Self {
        Self::new(self.x * other.x, self.y * other.y, self.z * other.z)
    }
}

// 逐分量除法（Vec3 / Vec3）
impl<T: Div<Output = T>> Div for XYZ<T> {
    type Output = Self;
    #[inline]
    fn div(self, other: Self) -> Self {
        Self::new(self.x / other.x, self.y / other.y, self.z / other.z)
    }
}

// 标量乘法（Vec3 * f32）
impl<T: Clone + Mul<Output = T>> Mul<T> for XYZ<T> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self::new(
            self.x * scalar.clone(),
            self.y * scalar.clone(),
            self.z * scalar,
        )
    }
}

// 反向标量乘法（f32 * Vec3）
impl Mul<XYZ<f32>> for f32 {
    type Output = XYZ<f32>;
    #[inline]
    fn mul(self, vec: XYZ<f32>) -> XYZ<f32> {
        vec * self
    }
}

impl Mul<XYZ<f64>> for f64 {
    type Output = XYZ<f64>;
    #[inline]
    fn mul(self, vec: XYZ<f64>) -> XYZ<f64> {
        vec * self
    }
}

// 标量引用乘法（Vec3 * &f32）
impl Mul<&f32> for XYZ<f32> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: &f32) -> Self {
        self * *scalar
    }
}

impl Mul<&f64> for XYZ<f64> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: &f64) -> Self {
        self * *scalar
    }
}

// 标量除法（Vec3 / f32）
impl<T: Clone + Div<Output = T>> Div<T> for XYZ<T> {
    type Output = Self;
    #[inline]
    fn div(self, scalar: T) -> Self {
        Self::new(
            self.x / scalar.clone(),
            self.y / scalar.clone(),
            self.z / scalar,
        )
    }
}

impl<T: Neg<Output = T>> Neg for XYZ<T> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}
