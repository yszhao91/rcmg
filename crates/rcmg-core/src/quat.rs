//! 四元数（泛型）

use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use crate::{Mat3, Mat4, XYZ, XYZW};
use core::ops::{Add, Mul, MulAssign, Neg, Sub};

/// 四元数（w + xi + yj + zk）
///
/// # 内存布局
///
/// ```text
/// [x, y, z, w]
/// ```
///
/// # 用途
///
/// - 3D 旋转表示（无万向锁）
/// - 旋转插值（Slerp）
/// - 姿态控制
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Quat<T = f32> {
    /// X 分量（i）
    pub x: T,
    /// Y 分量（j）
    pub y: T,
    /// Z 分量（k）
    pub z: T,
    /// W 分量（实部）
    pub w: T,
}

impl<T: Scalar> Quat<T> {
    /// 单位四元数常量（无旋转）
    pub const IDENTITY: Self = Self {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ONE,
    };

    /// 创建新四元数
    #[inline]
    pub fn from_xyzw(x: T, y: T, z: T, w: T) -> Self {
        Self { x, y, z, w }
    }

    /// 单位四元数（无旋转）
    #[inline]
    pub fn identity() -> Self {
        Self::IDENTITY
    }

    /// 点积
    #[inline]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    /// 长度的平方
    #[inline]
    pub fn length_squared(self) -> T {
        self.dot(self)
    }

    /// 转换为 XYZW
    #[inline]
    pub fn to_xyzw(self) -> XYZW<T> {
        XYZW::new(self.x, self.y, self.z, self.w)
    }

    /// 从 XYZW 创建
    #[inline]
    pub fn from_xyzw_vec(v: XYZW<T>) -> Self {
        Self::from_xyzw(v.x, v.y, v.z, v.w)
    }
}

// 浮点数专用方法
impl<T: FloatScalar + SignedScalar + Neg<Output = T>> Quat<T> {
    /// 长度
    #[inline]
    pub fn length(self) -> T {
        self.length_squared().sqrt()
    }

    /// 归一化
    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        Self::from_xyzw(self.x / len, self.y / len, self.z / len, self.w / len)
    }

    /// 共轭四元数
    #[inline]
    pub fn conjugate(self) -> Self {
        Self::from_xyzw(
            SignedScalar::neg(self.x),
            SignedScalar::neg(self.y),
            SignedScalar::neg(self.z),
            self.w,
        )
    }

    /// 逆四元数
    #[inline]
    pub fn inverse(self) -> Self {
        let len_sq = self.length_squared();
        let conj = self.conjugate();
        Self::from_xyzw(
            conj.x / len_sq,
            conj.y / len_sq,
            conj.z / len_sq,
            conj.w / len_sq,
        )
    }

    /// 从轴角创建
    #[inline]
    pub fn from_axis_angle(axis: XYZ<T>, angle: T) -> Self {
        let two = T::one() + T::one();
        let half_angle = angle / two;
        let (sin, cos) = half_angle.sin_cos();
        Self::from_xyzw(axis.x * sin, axis.y * sin, axis.z * sin, cos)
    }

    /// 从欧拉角创建（ZYX 顺序）
    #[inline]
    pub fn from_euler(roll: T, pitch: T, yaw: T) -> Self {
        let two = T::one() + T::one();
        let (sr, cr) = (roll / two).sin_cos();
        let (sp, cp) = (pitch / two).sin_cos();
        let (sy, cy) = (yaw / two).sin_cos();

        Self::from_xyzw(
            sr * cp * cy - cr * sp * sy,
            cr * sp * cy + sr * cp * sy,
            cr * cp * sy - sr * sp * cy,
            cr * cp * cy + sr * sp * sy,
        )
    }

    /// 绕 X 轴旋转
    #[inline]
    pub fn from_rotation_x(angle: T) -> Self {
        let two = T::one() + T::one();
        let half_angle = angle / two;
        let (sin, cos) = half_angle.sin_cos();
        Self::from_xyzw(sin, T::zero(), T::zero(), cos)
    }

    /// 绕 Y 轴旋转
    #[inline]
    pub fn from_rotation_y(angle: T) -> Self {
        let two = T::one() + T::one();
        let half_angle = angle / two;
        let (sin, cos) = half_angle.sin_cos();
        Self::from_xyzw(T::zero(), sin, T::zero(), cos)
    }

    /// 绕 Z 轴旋转
    #[inline]
    pub fn from_rotation_z(angle: T) -> Self {
        let two = T::one() + T::one();
        let half_angle = angle / two;
        let (sin, cos) = half_angle.sin_cos();
        Self::from_xyzw(T::zero(), T::zero(), sin, cos)
    }

    /// 旋转向量
    #[inline]
    pub fn mul_vec3(self, v: XYZ<T>) -> XYZ<T> {
        let two = T::one() + T::one();
        let qv = XYZ::new(self.x, self.y, self.z);
        let uv = qv.cross(v);
        let uuv = qv.cross(uv);
        v + (uv * self.w + uuv) * two
    }

    /// 转换为 3x3 旋转矩阵
    #[inline]
    pub fn to_mat3(self) -> Mat3<T> {
        let two = T::one() + T::one();
        let x2 = self.x * two;
        let y2 = self.y * two;
        let z2 = self.z * two;
        let xx = self.x * x2;
        let xy = self.x * y2;
        let xz = self.x * z2;
        let yy = self.y * y2;
        let yz = self.y * z2;
        let zz = self.z * z2;
        let wx = self.w * x2;
        let wy = self.w * y2;
        let wz = self.w * z2;

        Mat3::from_cols(
            XYZ::new(T::one() - (yy + zz), xy + wz, xz - wy),
            XYZ::new(xy - wz, T::one() - (xx + zz), yz + wx),
            XYZ::new(xz + wy, yz - wx, T::one() - (xx + yy)),
        )
    }

    /// 从 3x3 旋转矩阵创建四元数
    ///
    /// 使用 Shepperd 方法，数值稳定
    #[inline]
    pub fn from_mat3(mat: Mat3<T>) -> Self {
        let trace = mat.x_axis.x + mat.y_axis.y + mat.z_axis.z;
        let half = T::one() / (T::one() + T::one());

        if trace > T::zero() {
            let s = (T::one() + trace).sqrt();
            let w = s * half;
            let s = half / s;
            Self::from_xyzw(
                (mat.y_axis.z - mat.z_axis.y) * s,
                (mat.z_axis.x - mat.x_axis.z) * s,
                (mat.x_axis.y - mat.y_axis.x) * s,
                w,
            )
        } else if mat.x_axis.x > mat.y_axis.y && mat.x_axis.x > mat.z_axis.z {
            let s = (T::one() + mat.x_axis.x - mat.y_axis.y - mat.z_axis.z).sqrt();
            let x = s * half;
            let s = half / s;
            Self::from_xyzw(
                x,
                (mat.x_axis.y + mat.y_axis.x) * s,
                (mat.z_axis.x + mat.x_axis.z) * s,
                (mat.y_axis.z - mat.z_axis.y) * s,
            )
        } else if mat.y_axis.y > mat.z_axis.z {
            let s = (T::one() + mat.y_axis.y - mat.x_axis.x - mat.z_axis.z).sqrt();
            let y = s * half;
            let s = half / s;
            Self::from_xyzw(
                (mat.x_axis.y + mat.y_axis.x) * s,
                y,
                (mat.y_axis.z + mat.z_axis.y) * s,
                (mat.z_axis.x - mat.x_axis.z) * s,
            )
        } else {
            let s = (T::one() + mat.z_axis.z - mat.x_axis.x - mat.y_axis.y).sqrt();
            let z = s * half;
            let s = half / s;
            Self::from_xyzw(
                (mat.z_axis.x + mat.x_axis.z) * s,
                (mat.y_axis.z + mat.z_axis.y) * s,
                z,
                (mat.x_axis.y - mat.y_axis.x) * s,
            )
        }
    }

    /// 转换为 4x4 旋转矩阵
    #[inline]
    pub fn to_mat4(self) -> Mat4<T> {
        let two = T::one() + T::one();
        let x2 = self.x * two;
        let y2 = self.y * two;
        let z2 = self.z * two;
        let xx = self.x * x2;
        let xy = self.x * y2;
        let xz = self.x * z2;
        let yy = self.y * y2;
        let yz = self.y * z2;
        let zz = self.z * z2;
        let wx = self.w * x2;
        let wy = self.w * y2;
        let wz = self.w * z2;

        Mat4::from_cols(
            XYZW::new(T::one() - (yy + zz), xy + wz, xz - wy, T::zero()),
            XYZW::new(xy - wz, T::one() - (xx + zz), yz + wx, T::zero()),
            XYZW::new(xz + wy, yz - wx, T::one() - (xx + yy), T::zero()),
            XYZW::new(T::zero(), T::zero(), T::zero(), T::one()),
        )
    }

    /// 线性插值（Lerp）
    #[inline]
    pub fn lerp(self, other: Self, t: T) -> Self {
        let one_minus_t = T::one() - t;
        Self::from_xyzw(
            self.x * one_minus_t + other.x * t,
            self.y * one_minus_t + other.y * t,
            self.z * one_minus_t + other.z * t,
            self.w * one_minus_t + other.w * t,
        )
        .normalize()
    }

    /// 球面线性插值（Slerp）
    #[inline]
    pub fn slerp(self, end: Self, t: T) -> Self {
        // 计算点积
        let mut dot = self.dot(end);

        // 如果点积为负，取反 end 以选择最短路径
        let mut end = end;
        if dot < T::zero() {
            end = Self::from_xyzw(-end.x, -end.y, -end.z, -end.w);
            dot = -dot;
        }

        // 如果四元数非常接近，使用线性插值
        const DOT_THRESHOLD: f32 = 0.9995;
        if dot > T::from_f32(DOT_THRESHOLD) {
            // 线性插值 + 归一化
            return self.lerp(end, t);
        }

        // Clamp dot to valid range
        let dot = if dot > T::one() { T::one() } else { dot };

        // 使用标准 slerp 公式
        let theta = dot.acos();
        let sin_theta = theta.sin();

        // 如果 sin(theta) 太小，回退到 lerp
        if sin_theta.abs() < T::from_f32(0.001) {
            return self.lerp(end, t);
        }

        let inv_sin_theta = T::one() / sin_theta;
        let scale_self = ((T::one() - t) * theta).sin() * inv_sin_theta;
        let scale_end = (t * theta).sin() * inv_sin_theta;

        Self::from_xyzw(
            self.x * scale_self + end.x * scale_end,
            self.y * scale_self + end.y * scale_end,
            self.z * scale_self + end.z * scale_end,
            self.w * scale_self + end.w * scale_end,
        )
    }

    /// 快速球面线性插值（使用归一化线性插值 - nlerp）
    ///
    /// 注意：这不是真正的球面插值，但对于大多数情况足够精确且快得多
    #[inline]
    pub fn slerp_fast(self, end: Self, t: T) -> Self {
        let dot = self.dot(end);
        let mut end = end;

        // 如果点积为负，取反 end 以选择最短路径
        if dot < T::zero() {
            end = Self::from_xyzw(-end.x, -end.y, -end.z, -end.w);
        }

        // 直接使用 nlerp（归一化线性插值）
        // 比 slerp 快得多，对于小角度几乎相同
        self.lerp(end, t)
    }
}

// 四元数乘法
impl<T: Scalar> Mul for Quat<T> {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self::from_xyzw(
            self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
            self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
        )
    }
}

impl<T: Scalar> MulAssign for Quat<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

// 四元数加法
impl<T: Scalar> Add for Quat<T> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::from_xyzw(
            self.x + rhs.x,
            self.y + rhs.y,
            self.z + rhs.z,
            self.w + rhs.w,
        )
    }
}

// 四元数减法
impl<T: Scalar> Sub for Quat<T> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::from_xyzw(
            self.x - rhs.x,
            self.y - rhs.y,
            self.z - rhs.z,
            self.w - rhs.w,
        )
    }
}

// 标量乘法
impl<T: Scalar> Mul<T> for Quat<T> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self::from_xyzw(
            self.x * scalar,
            self.y * scalar,
            self.z * scalar,
            self.w * scalar,
        )
    }
}

// Quat * Vec3（旋转向量）
impl<T: FloatScalar + SignedScalar + Neg<Output = T>> Mul<XYZ<T>> for Quat<T> {
    type Output = XYZ<T>;
    #[inline]
    fn mul(self, v: XYZ<T>) -> XYZ<T> {
        self.mul_vec3(v)
    }
}

mod simd;
mod normalization;

#[cfg(test)]
mod tests;
