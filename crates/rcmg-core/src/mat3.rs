//! 3x3 矩阵（泛型）

use crate::XYZ;
use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use core::ops::{Add, Mul, Neg, Sub};

/// 3x3 矩阵（列主序）
///
/// # 内存布局
///
/// ```text
/// [x_axis.x, x_axis.y, x_axis.z,
///  y_axis.x, y_axis.y, y_axis.z,
///  z_axis.x, z_axis.y, z_axis.z]
/// ```
///
/// 列主序存储，与 OpenGL/WGSL 一致
///
/// # 用途
///
/// - 3D 旋转变换
/// - 3D 缩放变换
/// - 法线变换
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Mat3<T = f32> {
    /// X 轴（第一列）
    pub x_axis: XYZ<T>,
    /// Y 轴（第二列）
    pub y_axis: XYZ<T>,
    /// Z 轴（第三列）
    pub z_axis: XYZ<T>,
}

impl<T: Scalar> Mat3<T> {
    /// 创建新矩阵
    #[inline]
    pub fn from_cols(x_axis: XYZ<T>, y_axis: XYZ<T>, z_axis: XYZ<T>) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
        }
    }

    /// 创建单位矩阵
    #[inline]
    pub fn identity() -> Self {
        Self {
            x_axis: XYZ::new(T::one(), T::zero(), T::zero()),
            y_axis: XYZ::new(T::zero(), T::one(), T::zero()),
            z_axis: XYZ::new(T::zero(), T::zero(), T::one()),
        }
    }

    /// 创建零矩阵
    #[inline]
    pub fn zero() -> Self {
        Self {
            x_axis: XYZ::splat(T::zero()),
            y_axis: XYZ::splat(T::zero()),
            z_axis: XYZ::splat(T::zero()),
        }
    }

    /// 从对角元素创建对角矩阵
    #[inline]
    pub fn from_diagonal(diagonal: XYZ<T>) -> Self {
        Self {
            x_axis: XYZ::new(diagonal.x, T::zero(), T::zero()),
            y_axis: XYZ::new(T::zero(), diagonal.y, T::zero()),
            z_axis: XYZ::new(T::zero(), T::zero(), diagonal.z),
        }
    }

    /// 转置
    #[inline]
    pub fn transpose(self) -> Self {
        Self {
            x_axis: XYZ::new(self.x_axis.x, self.y_axis.x, self.z_axis.x),
            y_axis: XYZ::new(self.x_axis.y, self.y_axis.y, self.z_axis.y),
            z_axis: XYZ::new(self.x_axis.z, self.y_axis.z, self.z_axis.z),
        }
    }

    /// 行列式
    #[inline]
    pub fn determinant(self) -> T {
        self.x_axis.x * (self.y_axis.y * self.z_axis.z - self.y_axis.z * self.z_axis.y)
            - self.x_axis.y * (self.y_axis.x * self.z_axis.z - self.y_axis.z * self.z_axis.x)
            + self.x_axis.z * (self.y_axis.x * self.z_axis.y - self.y_axis.y * self.z_axis.x)
    }
}

// 浮点数专用方法
impl<T: FloatScalar + SignedScalar + Neg<Output = T>> Mat3<T> {
    /// 创建缩放矩阵
    #[inline]
    pub fn from_scale(scale: XYZ<T>) -> Self {
        Self {
            x_axis: XYZ::new(scale.x, T::zero(), T::zero()),
            y_axis: XYZ::new(T::zero(), scale.y, T::zero()),
            z_axis: XYZ::new(T::zero(), T::zero(), scale.z),
        }
    }

    /// 从轴角创建旋转矩阵
    #[inline]
    pub fn from_axis_angle(axis: XYZ<T>, angle: T) -> Self {
        let (sin, cos) = angle.sin_cos();
        let one_minus_cos = T::one() - cos;
        let x = axis.x;
        let y = axis.y;
        let z = axis.z;

        Self {
            x_axis: XYZ::new(
                cos + x * x * one_minus_cos,
                x * y * one_minus_cos + z * sin,
                x * z * one_minus_cos - y * sin,
            ),
            y_axis: XYZ::new(
                x * y * one_minus_cos - z * sin,
                cos + y * y * one_minus_cos,
                y * z * one_minus_cos + x * sin,
            ),
            z_axis: XYZ::new(
                x * z * one_minus_cos + y * sin,
                y * z * one_minus_cos - x * sin,
                cos + z * z * one_minus_cos,
            ),
        }
    }

    /// 绕 X 轴旋转
    #[inline]
    pub fn from_rotation_x(angle: T) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            x_axis: XYZ::new(T::one(), T::zero(), T::zero()),
            y_axis: XYZ::new(T::zero(), cos, sin),
            z_axis: XYZ::new(T::zero(), SignedScalar::neg(sin), cos),
        }
    }

    /// 绕 Y 轴旋转
    #[inline]
    pub fn from_rotation_y(angle: T) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            x_axis: XYZ::new(cos, T::zero(), SignedScalar::neg(sin)),
            y_axis: XYZ::new(T::zero(), T::one(), T::zero()),
            z_axis: XYZ::new(sin, T::zero(), cos),
        }
    }

    /// 绕 Z 轴旋转
    #[inline]
    pub fn from_rotation_z(angle: T) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            x_axis: XYZ::new(cos, sin, T::zero()),
            y_axis: XYZ::new(SignedScalar::neg(sin), cos, T::zero()),
            z_axis: XYZ::new(T::zero(), T::zero(), T::one()),
        }
    }

    /// 逆矩阵
    #[inline]
    pub fn inverse(self) -> Self {
        let det = self.determinant();
        let inv_det = T::one() / det;

        let m00 = self.y_axis.y * self.z_axis.z - self.y_axis.z * self.z_axis.y;
        let m01 = self.x_axis.z * self.z_axis.y - self.x_axis.y * self.z_axis.z;
        let m02 = self.x_axis.y * self.y_axis.z - self.x_axis.z * self.y_axis.y;

        let m10 = self.y_axis.z * self.z_axis.x - self.y_axis.x * self.z_axis.z;
        let m11 = self.x_axis.x * self.z_axis.z - self.x_axis.z * self.z_axis.x;
        let m12 = self.x_axis.z * self.y_axis.x - self.x_axis.x * self.y_axis.z;

        let m20 = self.y_axis.x * self.z_axis.y - self.y_axis.y * self.z_axis.x;
        let m21 = self.x_axis.y * self.z_axis.x - self.x_axis.x * self.z_axis.y;
        let m22 = self.x_axis.x * self.y_axis.y - self.x_axis.y * self.y_axis.x;

        Self {
            x_axis: XYZ::new(m00 * inv_det, m01 * inv_det, m02 * inv_det),
            y_axis: XYZ::new(m10 * inv_det, m11 * inv_det, m12 * inv_det),
            z_axis: XYZ::new(m20 * inv_det, m21 * inv_det, m22 * inv_det),
        }
    }
}

// f32 专用方法
impl Mat3<f32> {
    /// 单位矩阵常量
    pub const IDENTITY: Self = Self {
        x_axis: XYZ {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        y_axis: XYZ {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        z_axis: XYZ {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    };

    /// 零矩阵常量
    pub const ZERO: Self = Self {
        x_axis: XYZ {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        y_axis: XYZ {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        z_axis: XYZ {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    };

    /// 从四元数创建旋转矩阵
    #[inline]
    pub fn from_quat(q: crate::Quat<f32>) -> Self {
        let x2 = q.x + q.x;
        let y2 = q.y + q.y;
        let z2 = q.z + q.z;
        let xx = q.x * x2;
        let xy = q.x * y2;
        let xz = q.x * z2;
        let yy = q.y * y2;
        let yz = q.y * z2;
        let zz = q.z * z2;
        let wx = q.w * x2;
        let wy = q.w * y2;
        let wz = q.w * z2;

        Self {
            x_axis: XYZ::new(1.0 - (yy + zz), xy + wz, xz - wy),
            y_axis: XYZ::new(xy - wz, 1.0 - (xx + zz), yz + wx),
            z_axis: XYZ::new(xz + wy, yz - wx, 1.0 - (xx + yy)),
        }
    }
}

// 矩阵乘法
impl<T: Scalar> Mul for Mat3<T> {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self {
            x_axis: XYZ::new(
                self.x_axis.x * rhs.x_axis.x
                    + self.y_axis.x * rhs.x_axis.y
                    + self.z_axis.x * rhs.x_axis.z,
                self.x_axis.y * rhs.x_axis.x
                    + self.y_axis.y * rhs.x_axis.y
                    + self.z_axis.y * rhs.x_axis.z,
                self.x_axis.z * rhs.x_axis.x
                    + self.y_axis.z * rhs.x_axis.y
                    + self.z_axis.z * rhs.x_axis.z,
            ),
            y_axis: XYZ::new(
                self.x_axis.x * rhs.y_axis.x
                    + self.y_axis.x * rhs.y_axis.y
                    + self.z_axis.x * rhs.y_axis.z,
                self.x_axis.y * rhs.y_axis.x
                    + self.y_axis.y * rhs.y_axis.y
                    + self.z_axis.y * rhs.y_axis.z,
                self.x_axis.z * rhs.y_axis.x
                    + self.y_axis.z * rhs.y_axis.y
                    + self.z_axis.z * rhs.y_axis.z,
            ),
            z_axis: XYZ::new(
                self.x_axis.x * rhs.z_axis.x
                    + self.y_axis.x * rhs.z_axis.y
                    + self.z_axis.x * rhs.z_axis.z,
                self.x_axis.y * rhs.z_axis.x
                    + self.y_axis.y * rhs.z_axis.y
                    + self.z_axis.y * rhs.z_axis.z,
                self.x_axis.z * rhs.z_axis.x
                    + self.y_axis.z * rhs.z_axis.y
                    + self.z_axis.z * rhs.z_axis.z,
            ),
        }
    }
}

// 矩阵向量乘法
impl<T: Scalar> Mul<XYZ<T>> for Mat3<T> {
    type Output = XYZ<T>;
    #[inline]
    fn mul(self, rhs: XYZ<T>) -> XYZ<T> {
        XYZ::new(
            self.x_axis.x * rhs.x + self.y_axis.x * rhs.y + self.z_axis.x * rhs.z,
            self.x_axis.y * rhs.x + self.y_axis.y * rhs.y + self.z_axis.y * rhs.z,
            self.x_axis.z * rhs.x + self.y_axis.z * rhs.y + self.z_axis.z * rhs.z,
        )
    }
}

// 矩阵加法
impl<T: Scalar> Add for Mat3<T> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self {
            x_axis: self.x_axis + rhs.x_axis,
            y_axis: self.y_axis + rhs.y_axis,
            z_axis: self.z_axis + rhs.z_axis,
        }
    }
}

// 矩阵减法
impl<T: Scalar> Sub for Mat3<T> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self {
            x_axis: self.x_axis - rhs.x_axis,
            y_axis: self.y_axis - rhs.y_axis,
            z_axis: self.z_axis - rhs.z_axis,
        }
    }
}

// 标量乘法
impl<T: Scalar> Mul<T> for Mat3<T> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self {
            x_axis: self.x_axis * scalar,
            y_axis: self.y_axis * scalar,
            z_axis: self.z_axis * scalar,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let m = Mat3::<f32>::identity();
        let v = XYZ::new(1.0, 2.0, 3.0);
        assert_eq!(m * v, v);
    }

    #[test]
    fn test_scale() {
        let m = Mat3::from_scale(XYZ::new(2.0, 3.0, 4.0));
        let v = XYZ::new(1.0, 1.0, 1.0);
        assert_eq!(m * v, XYZ::new(2.0, 3.0, 4.0));
    }

    #[test]
    fn test_rotation_x() {
        use core::f32::consts::PI;
        let m = Mat3::from_rotation_x(PI / 2.0);
        let v = XYZ::new(0.0, 1.0, 0.0);
        let result = m * v;
        assert!(result.x.abs() < 1e-6);
        assert!(result.y.abs() < 1e-6);
        assert!((result.z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_determinant() {
        let m = Mat3::from_cols(
            XYZ::new(1.0, 2.0, 3.0),
            XYZ::new(4.0, 5.0, 6.0),
            XYZ::new(7.0, 8.0, 10.0),
        );
        assert_eq!(m.determinant(), -3.0);
    }

    #[test]
    fn test_transpose() {
        let m = Mat3::from_cols(
            XYZ::new(1.0, 2.0, 3.0),
            XYZ::new(4.0, 5.0, 6.0),
            XYZ::new(7.0, 8.0, 9.0),
        );
        let t = m.transpose();
        assert_eq!(t.x_axis, XYZ::new(1.0, 4.0, 7.0));
        assert_eq!(t.y_axis, XYZ::new(2.0, 5.0, 8.0));
        assert_eq!(t.z_axis, XYZ::new(3.0, 6.0, 9.0));
    }

    #[test]
    fn test_f64() {
        let m = Mat3::<f64>::identity();
        let v = XYZ::new(1.0, 2.0, 3.0);
        assert_eq!(m * v, v);
    }

    #[test]
    fn test_zero_matrix() {
        // 边界条件：零矩阵
        let m = Mat3::<f32>::zero();
        let v = XYZ::new(1.0, 2.0, 3.0);
        assert_eq!(m * v, XYZ::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_determinant_identity() {
        // 边界条件：单位矩阵的行列式
        let m = Mat3::<f32>::identity();
        assert_eq!(m.determinant(), 1.0);
    }

    #[test]
    fn test_determinant_zero() {
        // 边界条件：零矩阵的行列式
        let m = Mat3::<f32>::zero();
        assert_eq!(m.determinant(), 0.0);
    }

    #[test]
    fn test_transpose_identity() {
        // 边界条件：单位矩阵的转置
        let m = Mat3::<f32>::identity();
        let t = m.transpose();
        assert_eq!(t, m);
    }

    #[test]
    fn test_transpose_twice() {
        // 边界条件：转置两次
        let m = Mat3::from_cols(
            XYZ::new(1.0, 2.0, 3.0),
            XYZ::new(4.0, 5.0, 6.0),
            XYZ::new(7.0, 8.0, 9.0),
        );
        let t = m.transpose().transpose();
        assert_eq!(t, m);
    }

    #[test]
    fn test_scale_zero() {
        // 边界条件：零缩放
        let m = Mat3::from_scale(XYZ::new(0.0, 0.0, 0.0));
        let v = XYZ::new(1.0, 2.0, 3.0);
        assert_eq!(m * v, XYZ::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_scale_negative() {
        // 边界条件：负缩放
        let m = Mat3::from_scale(XYZ::new(-1.0, -1.0, -1.0));
        let v = XYZ::new(1.0, 2.0, 3.0);
        assert_eq!(m * v, XYZ::new(-1.0, -2.0, -3.0));
    }

    #[test]
    fn test_rotation_zero_angle() {
        // 边界条件：零角度旋转
        let m = Mat3::from_rotation_x(0.0);
        assert_eq!(m, Mat3::identity());
    }

    #[test]
    fn test_rotation_full_circle() {
        // 边界条件：360度旋转
        let m = Mat3::from_rotation_x(2.0 * core::f32::consts::PI);
        let v = XYZ::new(0.0, 1.0, 0.0);
        let result = m * v;
        assert!((result.x - 0.0).abs() < 1e-5);
        assert!((result.y - 1.0).abs() < 1e-5);
        assert!((result.z - 0.0).abs() < 1e-5);
    }

    #[test]
    fn test_mul_identity() {
        // 边界条件：与单位矩阵相乘
        let m = Mat3::from_cols(
            XYZ::new(1.0, 2.0, 3.0),
            XYZ::new(4.0, 5.0, 6.0),
            XYZ::new(7.0, 8.0, 9.0),
        );
        let identity = Mat3::identity();
        let result = m * identity;
        assert_eq!(result, m);
    }

    #[test]
    fn test_from_diagonal_identity() {
        // 边界条件：对角元素全为1
        let m = Mat3::from_diagonal(XYZ::new(1.0, 1.0, 1.0));
        assert_eq!(m, Mat3::identity());
    }

    #[test]
    fn test_from_diagonal_zero() {
        // 边界条件：对角元素全为0
        let m = Mat3::from_diagonal(XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(m, Mat3::zero());
    }

    #[test]
    fn test_inverse_identity() {
        // 边界条件：单位矩阵的逆
        let m = Mat3::<f32>::identity();
        let inv = m.inverse();
        assert_eq!(inv, m);
    }

    #[test]
    fn test_rotation_y_90() {
        // 测试 Y 轴 90 度旋转
        use core::f32::consts::PI;
        let m = Mat3::from_rotation_y(PI / 2.0);
        let v = XYZ::new(1.0, 0.0, 0.0);
        let result = m * v;
        assert!(result.x.abs() < 1e-6);
        assert!(result.y.abs() < 1e-6);
        assert!((result.z + 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_rotation_z_90() {
        // 测试 Z 轴 90 度旋转
        use core::f32::consts::PI;
        let m = Mat3::from_rotation_z(PI / 2.0);
        let v = XYZ::new(1.0, 0.0, 0.0);
        let result = m * v;
        assert!(result.x.abs() < 1e-6);
        assert!((result.y - 1.0).abs() < 1e-6);
        assert!(result.z.abs() < 1e-6);
    }

    #[test]
    fn test_very_small_scale() {
        // 数值稳定性：极小缩放
        let m = Mat3::from_scale(XYZ::new(1e-10, 1e-10, 1e-10));
        let v = XYZ::new(1.0, 1.0, 1.0);
        let result = m * v;
        assert!(result.x < 1e-9);
        assert!(result.y < 1e-9);
        assert!(result.z < 1e-9);
    }

    #[test]
    fn test_very_large_scale() {
        // 数值稳定性：极大缩放
        let m = Mat3::from_scale(XYZ::new(1e6, 1e6, 1e6));
        let v = XYZ::new(1.0, 1.0, 1.0);
        let result = m * v;
        assert!((result.x - 1e6).abs() < 1.0);
        assert!((result.y - 1e6).abs() < 1.0);
        assert!((result.z - 1e6).abs() < 1.0);
    }

    // ========== 额外边界条件测试 ==========

    #[test]
    fn test_zero_matrix_multiply() {
        let zero = Mat3::<f32>::zero();
        let v = XYZ::new(1.0, 2.0, 3.0);
        let result = zero * v;
        assert_eq!(result, XYZ::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_mixed_scale() {
        let m = Mat3::from_scale(XYZ::new(2.0, -3.0, 0.5));
        let v = XYZ::new(1.0, 1.0, 1.0);
        let result = m * v;
        assert_eq!(result, XYZ::new(2.0, -3.0, 0.5));
    }

    #[test]
    fn test_matrix_multiply_associativity() {
        let a = Mat3::from_scale(XYZ::new(2.0, 2.0, 2.0));
        let b = Mat3::from_rotation_x(1.0);
        let c = Mat3::from_rotation_y(0.5);
        let left = (a * b) * c;
        let right = a * (b * c);
        assert!((left.x_axis.x - right.x_axis.x).abs() < 1e-5);
        assert!((left.x_axis.y - right.x_axis.y).abs() < 1e-5);
        assert!((left.x_axis.z - right.x_axis.z).abs() < 1e-5);
        assert!((left.y_axis.x - right.y_axis.x).abs() < 1e-5);
        assert!((left.y_axis.y - right.y_axis.y).abs() < 1e-5);
        assert!((left.y_axis.z - right.y_axis.z).abs() < 1e-5);
        assert!((left.z_axis.x - right.z_axis.x).abs() < 1e-5);
        assert!((left.z_axis.y - right.z_axis.y).abs() < 1e-5);
        assert!((left.z_axis.z - right.z_axis.z).abs() < 1e-5);
    }

    #[test]
    fn test_determinant_scale() {
        let m = Mat3::from_scale(XYZ::new(2.0, 3.0, 4.0));
        assert!((m.determinant() - 24.0).abs() < 1e-6);
    }

    #[test]
    fn test_inverse_twice() {
        let m = Mat3::from_scale(XYZ::new(2.0, 3.0, 4.0));
        let result = m.inverse().inverse();
        assert!((result.x_axis.x - m.x_axis.x).abs() < 1e-5);
        assert!((result.x_axis.y - m.x_axis.y).abs() < 1e-5);
        assert!((result.x_axis.z - m.x_axis.z).abs() < 1e-5);
        assert!((result.y_axis.x - m.y_axis.x).abs() < 1e-5);
        assert!((result.y_axis.y - m.y_axis.y).abs() < 1e-5);
        assert!((result.y_axis.z - m.y_axis.z).abs() < 1e-5);
        assert!((result.z_axis.x - m.z_axis.x).abs() < 1e-5);
        assert!((result.z_axis.y - m.z_axis.y).abs() < 1e-5);
        assert!((result.z_axis.z - m.z_axis.z).abs() < 1e-5);
    }

    #[test]
    fn test_rotation_composition() {
        use core::f32::consts::PI;
        let rx = Mat3::from_rotation_x(PI / 4.0);
        let ry = Mat3::from_rotation_y(PI / 4.0);
        let rz = Mat3::from_rotation_z(PI / 4.0);
        let composed = rx * ry * rz;
        let v = XYZ::new(1.0, 0.0, 0.0);
        let result = composed * v;
        assert!(result.x.is_finite());
        assert!(result.y.is_finite());
        assert!(result.z.is_finite());
    }
}
