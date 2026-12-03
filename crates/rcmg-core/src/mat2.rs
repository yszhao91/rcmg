//! 2x2 矩阵（泛型）

use crate::XY;
use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use core::ops::{Add, Mul, Neg, Sub};

/// 2x2 矩阵（列主序）
///
/// # 内存布局
///
/// ```text
/// [x_axis.x, x_axis.y, y_axis.x, y_axis.y]
/// ```
///
/// 列主序存储，与 OpenGL/WGSL 一致
///
/// # 用途
///
/// - 2D 旋转变换
/// - 2D 缩放变换
/// - 2D 剪切变换
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Mat2<T = f32> {
    /// X 轴（第一列）
    pub x_axis: XY<T>,
    /// Y 轴（第二列）
    pub y_axis: XY<T>,
}

impl<T: Scalar> Mat2<T> {
    /// 创建新矩阵
    #[inline]
    pub fn from_cols(x_axis: XY<T>, y_axis: XY<T>) -> Self {
        Self { x_axis, y_axis }
    }

    /// 创建单位矩阵
    #[inline]
    pub fn identity() -> Self {
        Self {
            x_axis: XY::new(T::one(), T::zero()),
            y_axis: XY::new(T::zero(), T::one()),
        }
    }

    /// 创建零矩阵
    #[inline]
    pub fn zero() -> Self {
        Self {
            x_axis: XY::splat(T::zero()),
            y_axis: XY::splat(T::zero()),
        }
    }

    /// 转置
    #[inline]
    pub fn transpose(self) -> Self {
        Self {
            x_axis: XY::new(self.x_axis.x, self.y_axis.x),
            y_axis: XY::new(self.x_axis.y, self.y_axis.y),
        }
    }

    /// 行列式
    #[inline]
    pub fn determinant(self) -> T {
        self.x_axis.x * self.y_axis.y - self.x_axis.y * self.y_axis.x
    }
}

// 浮点数专用方法
impl<T: FloatScalar + SignedScalar + Neg<Output = T>> Mat2<T> {
    /// 创建旋转矩阵
    #[inline]
    pub fn from_angle(angle: T) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            x_axis: XY::new(cos, sin),
            y_axis: XY::new(SignedScalar::neg(sin), cos),
        }
    }

    /// 创建缩放矩阵
    #[inline]
    pub fn from_scale(scale: XY<T>) -> Self {
        Self {
            x_axis: XY::new(scale.x, T::zero()),
            y_axis: XY::new(T::zero(), scale.y),
        }
    }

    /// 逆矩阵
    #[inline]
    pub fn inverse(self) -> Self {
        let det = self.determinant();
        let inv_det = T::one() / det;
        Self {
            x_axis: XY::new(
                self.y_axis.y * inv_det,
                SignedScalar::neg(self.x_axis.y) * inv_det,
            ),
            y_axis: XY::new(
                SignedScalar::neg(self.y_axis.x) * inv_det,
                self.x_axis.x * inv_det,
            ),
        }
    }
}

// 矩阵乘法
impl<T: Scalar> Mul for Mat2<T> {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self {
            x_axis: XY::new(
                self.x_axis.x * rhs.x_axis.x + self.y_axis.x * rhs.x_axis.y,
                self.x_axis.y * rhs.x_axis.x + self.y_axis.y * rhs.x_axis.y,
            ),
            y_axis: XY::new(
                self.x_axis.x * rhs.y_axis.x + self.y_axis.x * rhs.y_axis.y,
                self.x_axis.y * rhs.y_axis.x + self.y_axis.y * rhs.y_axis.y,
            ),
        }
    }
}

// 矩阵向量乘法
impl<T: Scalar> Mul<XY<T>> for Mat2<T> {
    type Output = XY<T>;
    #[inline]
    fn mul(self, rhs: XY<T>) -> XY<T> {
        XY::new(
            self.x_axis.x * rhs.x + self.y_axis.x * rhs.y,
            self.x_axis.y * rhs.x + self.y_axis.y * rhs.y,
        )
    }
}

// 矩阵加法
impl<T: Scalar> Add for Mat2<T> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self {
            x_axis: self.x_axis + rhs.x_axis,
            y_axis: self.y_axis + rhs.y_axis,
        }
    }
}

// 矩阵减法
impl<T: Scalar> Sub for Mat2<T> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self {
            x_axis: self.x_axis - rhs.x_axis,
            y_axis: self.y_axis - rhs.y_axis,
        }
    }
}

// 标量乘法
impl<T: Scalar> Mul<T> for Mat2<T> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self {
            x_axis: self.x_axis * scalar,
            y_axis: self.y_axis * scalar,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let m = Mat2::<f32>::identity();
        let v = XY::new(3.0, 4.0);
        assert_eq!(m * v, v);
    }

    #[test]
    fn test_rotation() {
        use core::f32::consts::PI;
        let m = Mat2::from_angle(PI / 2.0);
        let v = XY::new(1.0, 0.0);
        let result = m * v;
        assert!((result.x - 0.0).abs() < 1e-6);
        assert!((result.y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_scale() {
        let m = Mat2::from_scale(XY::new(2.0, 3.0));
        let v = XY::new(1.0, 1.0);
        assert_eq!(m * v, XY::new(2.0, 3.0));
    }

    #[test]
    fn test_determinant() {
        let m = Mat2::from_cols(XY::new(1.0, 2.0), XY::new(3.0, 4.0));
        assert_eq!(m.determinant(), -2.0);
    }

    #[test]
    fn test_inverse() {
        let m = Mat2::from_cols(XY::new(1.0, 2.0), XY::new(3.0, 4.0));
        let inv = m.inverse();
        let identity = m * inv;
        assert!((identity.x_axis.x - 1.0).abs() < 1e-6);
        assert!((identity.y_axis.y - 1.0).abs() < 1e-6);
        assert!(identity.x_axis.y.abs() < 1e-6);
        assert!(identity.y_axis.x.abs() < 1e-6);
    }

    #[test]
    fn test_transpose() {
        let m = Mat2::from_cols(XY::new(1.0, 2.0), XY::new(3.0, 4.0));
        let t = m.transpose();
        assert_eq!(t.x_axis, XY::new(1.0, 3.0));
        assert_eq!(t.y_axis, XY::new(2.0, 4.0));
    }

    #[test]
    fn test_f64() {
        let m = Mat2::<f64>::identity();
        let v = XY::new(3.0, 4.0);
        assert_eq!(m * v, v);
    }
}
