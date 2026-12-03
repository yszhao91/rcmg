//! 4x4 矩阵（泛型）

use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use crate::{XYZ, XYZW};
use core::ops::{Add, Mul, Neg, Sub};

/// 4x4 矩阵（列主序）
///
/// # 内存布局
///
/// ```text
/// [x_axis.x, x_axis.y, x_axis.z, x_axis.w,
///  y_axis.x, y_axis.y, y_axis.z, y_axis.w,
///  z_axis.x, z_axis.y, z_axis.z, z_axis.w,
///  w_axis.x, w_axis.y, w_axis.z, w_axis.w]
/// ```
///
/// 列主序存储，与 OpenGL/WGSL 一致
///
/// # 用途
///
/// - 3D 变换（平移、旋转、缩放）
/// - 投影矩阵（透视、正交）
/// - 视图矩阵
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Mat4<T = f32> {
    /// X 轴（第一列）
    pub x_axis: XYZW<T>,
    /// Y 轴（第二列）
    pub y_axis: XYZW<T>,
    /// Z 轴（第三列）
    pub z_axis: XYZW<T>,
    /// W 轴（第四列）
    pub w_axis: XYZW<T>,
}

impl<T: Scalar> Mat4<T> {
    /// 单位矩阵常量
    pub const IDENTITY: Self = Self {
        x_axis: XYZW {
            x: T::ONE,
            y: T::ZERO,
            z: T::ZERO,
            w: T::ZERO,
        },
        y_axis: XYZW {
            x: T::ZERO,
            y: T::ONE,
            z: T::ZERO,
            w: T::ZERO,
        },
        z_axis: XYZW {
            x: T::ZERO,
            y: T::ZERO,
            z: T::ONE,
            w: T::ZERO,
        },
        w_axis: XYZW {
            x: T::ZERO,
            y: T::ZERO,
            z: T::ZERO,
            w: T::ONE,
        },
    };

    /// 零矩阵常量
    pub const ZERO: Self = Self {
        x_axis: XYZW {
            x: T::ZERO,
            y: T::ZERO,
            z: T::ZERO,
            w: T::ZERO,
        },
        y_axis: XYZW {
            x: T::ZERO,
            y: T::ZERO,
            z: T::ZERO,
            w: T::ZERO,
        },
        z_axis: XYZW {
            x: T::ZERO,
            y: T::ZERO,
            z: T::ZERO,
            w: T::ZERO,
        },
        w_axis: XYZW {
            x: T::ZERO,
            y: T::ZERO,
            z: T::ZERO,
            w: T::ZERO,
        },
    };

    /// 创建新矩阵
    #[inline]
    pub fn from_cols(x_axis: XYZW<T>, y_axis: XYZW<T>, z_axis: XYZW<T>, w_axis: XYZW<T>) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
            w_axis,
        }
    }

    /// 创建单位矩阵
    #[inline]
    pub fn identity() -> Self {
        Self::IDENTITY
    }

    /// 创建零矩阵
    #[inline]
    pub fn zero() -> Self {
        Self::ZERO
    }

    /// 转置
    #[inline]
    pub fn transpose(self) -> Self {
        Self {
            x_axis: XYZW::new(self.x_axis.x, self.y_axis.x, self.z_axis.x, self.w_axis.x),
            y_axis: XYZW::new(self.x_axis.y, self.y_axis.y, self.z_axis.y, self.w_axis.y),
            z_axis: XYZW::new(self.x_axis.z, self.y_axis.z, self.z_axis.z, self.w_axis.z),
            w_axis: XYZW::new(self.x_axis.w, self.y_axis.w, self.z_axis.w, self.w_axis.w),
        }
    }

    /// 计算 3x3 子矩阵的行列式（用于 4x4 行列式的余子式展开）
    #[inline]
    fn det3x3(matrix: [T; 9]) -> T {
        let [m00, m01, m02, m10, m11, m12, m20, m21, m22] = matrix;
        m00 * (m11 * m22 - m12 * m21) - m01 * (m10 * m22 - m12 * m20)
            + m02 * (m10 * m21 - m11 * m20)
    }

    /// 行列式
    ///
    /// 使用第一行的余子式展开法计算 4x4 矩阵的行列式。
    ///
    /// # 数学定义
    ///
    /// 对于 4x4 矩阵 M，行列式定义为：
    /// ```text
    /// det(M) = m00*C00 - m01*C01 + m02*C02 - m03*C03
    /// ```
    /// 其中 Cij 是代数余子式，即 (-1)^(i+j) 乘以删除第 i 行第 j 列后的子矩阵行列式。
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_core::{Mat4, XYZW};
    ///
    /// let m = Mat4::from_cols(
    ///     XYZW::new(1.0f32, 0.0, 0.0, 0.0),
    ///     XYZW::new(0.0, 2.0f32, 0.0, 0.0),
    ///     XYZW::new(0.0, 0.0, 3.0f32, 0.0),
    ///     XYZW::new(0.0, 0.0, 0.0, 4.0f32),
    /// );
    ///
    /// assert!((m.determinant() - 24.0f32).abs() < 1e-6);
    /// ```
    #[inline]
    pub fn determinant(self) -> T {
        let m00 = self.x_axis.x;
        let m01 = self.y_axis.x;
        let m02 = self.z_axis.x;
        let m03 = self.w_axis.x;
        let m10 = self.x_axis.y;
        let m11 = self.y_axis.y;
        let m12 = self.z_axis.y;
        let m13 = self.w_axis.y;
        let m20 = self.x_axis.z;
        let m21 = self.y_axis.z;
        let m22 = self.z_axis.z;
        let m23 = self.w_axis.z;
        let m30 = self.x_axis.w;
        let m31 = self.y_axis.w;
        let m32 = self.z_axis.w;
        let m33 = self.w_axis.w;

        let det0 = Self::det3x3([m11, m12, m13, m21, m22, m23, m31, m32, m33]);
        let det1 = Self::det3x3([m10, m12, m13, m20, m22, m23, m30, m32, m33]);
        let det2 = Self::det3x3([m10, m11, m13, m20, m21, m23, m30, m31, m33]);
        let det3 = Self::det3x3([m10, m11, m12, m20, m21, m22, m30, m31, m32]);

        m00 * det0 - m01 * det1 + m02 * det2 - m03 * det3
    }
}

// f32 专用 SIMD 优化
impl Mat4<f32> {
    /// SIMD 优化的矩阵乘法（使用 Mat4Simd 避免数据转换开销）
    #[inline]
    pub fn mul_simd(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            use crate::mat4_simd::Mat4Simd;

            // 使用 Mat4Simd 进行计算，避免多次数据转换
            let a_simd = Mat4Simd::from_mat4(self);
            let b_simd = Mat4Simd::from_mat4(rhs);
            let result_simd = a_simd.mul(b_simd);
            result_simd.to_mat4()
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self * rhs
        }
    }

    /// SIMD 优化的矩阵向量乘法
    #[inline]
    pub fn mul_vec_simd(self, rhs: XYZW<f32>) -> XYZW<f32> {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            use rcmg_simd::F32x4;

            let col0 = F32x4::new(self.x_axis.x, self.x_axis.y, self.x_axis.z, self.x_axis.w);
            let col1 = F32x4::new(self.y_axis.x, self.y_axis.y, self.y_axis.z, self.y_axis.w);
            let col2 = F32x4::new(self.z_axis.x, self.z_axis.y, self.z_axis.z, self.z_axis.w);
            let col3 = F32x4::new(self.w_axis.x, self.w_axis.y, self.w_axis.z, self.w_axis.w);

            let v0 = F32x4::splat(rhs.x);
            let v1 = F32x4::splat(rhs.y);
            let v2 = F32x4::splat(rhs.z);
            let v3 = F32x4::splat(rhs.w);

            let result = col0
                .mul(v0)
                .add(col1.mul(v1))
                .add(col2.mul(v2))
                .add(col3.mul(v3));

            let arr = result.to_array();
            XYZW::new(arr[0], arr[1], arr[2], arr[3])
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self * rhs
        }
    }

    /// SIMD 优化的转置
    #[inline]
    pub fn transpose_simd(self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            use rcmg_simd::F32x4;

            let col0 = F32x4::new(self.x_axis.x, self.x_axis.y, self.x_axis.z, self.x_axis.w);
            let col1 = F32x4::new(self.y_axis.x, self.y_axis.y, self.y_axis.z, self.y_axis.w);
            let col2 = F32x4::new(self.z_axis.x, self.z_axis.y, self.z_axis.z, self.z_axis.w);
            let col3 = F32x4::new(self.w_axis.x, self.w_axis.y, self.w_axis.z, self.w_axis.w);

            let tmp0 = col0.unpacklo(col1);
            let tmp2 = col0.unpackhi(col1);
            let tmp1 = col2.unpacklo(col3);
            let tmp3 = col2.unpackhi(col3);

            let row0 = tmp0.movelh(tmp1);
            let row1 = tmp1.movehl(tmp0);
            let row2 = tmp2.movelh(tmp3);
            let row3 = tmp3.movehl(tmp2);

            let r0 = row0.to_array();
            let r1 = row1.to_array();
            let r2 = row2.to_array();
            let r3 = row3.to_array();

            Self {
                x_axis: XYZW::new(r0[0], r0[1], r0[2], r0[3]),
                y_axis: XYZW::new(r1[0], r1[1], r1[2], r1[3]),
                z_axis: XYZW::new(r2[0], r2[1], r2[2], r2[3]),
                w_axis: XYZW::new(r3[0], r3[1], r3[2], r3[3]),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.transpose()
        }
    }
}

// 浮点数专用方法
impl<T: FloatScalar + SignedScalar + Neg<Output = T>> Mat4<T> {
    /// 创建平移矩阵
    #[inline]
    pub fn from_translation(translation: XYZ<T>) -> Self {
        Self {
            x_axis: XYZW::new(T::one(), T::zero(), T::zero(), T::zero()),
            y_axis: XYZW::new(T::zero(), T::one(), T::zero(), T::zero()),
            z_axis: XYZW::new(T::zero(), T::zero(), T::one(), T::zero()),
            w_axis: XYZW::new(translation.x, translation.y, translation.z, T::one()),
        }
    }

    /// 创建缩放矩阵
    #[inline]
    pub fn from_scale(scale: XYZ<T>) -> Self {
        Self {
            x_axis: XYZW::new(scale.x, T::zero(), T::zero(), T::zero()),
            y_axis: XYZW::new(T::zero(), scale.y, T::zero(), T::zero()),
            z_axis: XYZW::new(T::zero(), T::zero(), scale.z, T::zero()),
            w_axis: XYZW::new(T::zero(), T::zero(), T::zero(), T::one()),
        }
    }

    /// 从缩放、旋转、平移创建变换矩阵
    #[inline]
    pub fn from_scale_rotation_translation(
        scale: XYZ<T>,
        rotation: crate::Quat<T>,
        translation: XYZ<T>,
    ) -> Self {
        let two = T::one() + T::one();
        let x2 = rotation.x * two;
        let y2 = rotation.y * two;
        let z2 = rotation.z * two;
        let xx = rotation.x * x2;
        let xy = rotation.x * y2;
        let xz = rotation.x * z2;
        let yy = rotation.y * y2;
        let yz = rotation.y * z2;
        let zz = rotation.z * z2;
        let wx = rotation.w * x2;
        let wy = rotation.w * y2;
        let wz = rotation.w * z2;

        Self {
            x_axis: XYZW::new(
                (T::one() - (yy + zz)) * scale.x,
                (xy + wz) * scale.x,
                (xz - wy) * scale.x,
                T::zero(),
            ),
            y_axis: XYZW::new(
                (xy - wz) * scale.y,
                (T::one() - (xx + zz)) * scale.y,
                (yz + wx) * scale.y,
                T::zero(),
            ),
            z_axis: XYZW::new(
                (xz + wy) * scale.z,
                (yz - wx) * scale.z,
                (T::one() - (xx + yy)) * scale.z,
                T::zero(),
            ),
            w_axis: XYZW::new(translation.x, translation.y, translation.z, T::one()),
        }
    }

    /// 分解变换矩阵为缩放、旋转、平移
    #[inline]
    pub fn to_scale_rotation_translation(&self) -> (XYZ<T>, crate::Quat<T>, XYZ<T>) {
        let translation = XYZ::new(self.w_axis.x, self.w_axis.y, self.w_axis.z);

        let scale_x = XYZ::new(self.x_axis.x, self.x_axis.y, self.x_axis.z).length();
        let scale_y = XYZ::new(self.y_axis.x, self.y_axis.y, self.y_axis.z).length();
        let scale_z = XYZ::new(self.z_axis.x, self.z_axis.y, self.z_axis.z).length();
        let scale = XYZ::new(scale_x, scale_y, scale_z);

        // 提取旋转矩阵（去除缩放）
        let inv_scale_x = T::one() / scale_x;
        let inv_scale_y = T::one() / scale_y;
        let inv_scale_z = T::one() / scale_z;

        let m00 = self.x_axis.x * inv_scale_x;
        let m01 = self.x_axis.y * inv_scale_x;
        let m02 = self.x_axis.z * inv_scale_x;
        let m10 = self.y_axis.x * inv_scale_y;
        let m11 = self.y_axis.y * inv_scale_y;
        let m12 = self.y_axis.z * inv_scale_y;
        let m20 = self.z_axis.x * inv_scale_z;
        let m21 = self.z_axis.y * inv_scale_z;
        let m22 = self.z_axis.z * inv_scale_z;

        // 从旋转矩阵提取四元数
        let trace = m00 + m11 + m22;
        let rotation = if trace > T::zero() {
            let s = (trace + T::one()).sqrt();
            let two = T::one() + T::one();
            let inv_s = T::one() / (two * s);
            crate::Quat::from_xyzw(
                (m12 - m21) * inv_s,
                (m20 - m02) * inv_s,
                (m01 - m10) * inv_s,
                s / two,
            )
        } else if m00 > m11 && m00 > m22 {
            let s = (T::one() + m00 - m11 - m22).sqrt();
            let two = T::one() + T::one();
            let inv_s = T::one() / (two * s);
            crate::Quat::from_xyzw(
                s / two,
                (m01 + m10) * inv_s,
                (m02 + m20) * inv_s,
                (m12 - m21) * inv_s,
            )
        } else if m11 > m22 {
            let s = (T::one() + m11 - m00 - m22).sqrt();
            let two = T::one() + T::one();
            let inv_s = T::one() / (two * s);
            crate::Quat::from_xyzw(
                (m01 + m10) * inv_s,
                s / two,
                (m12 + m21) * inv_s,
                (m20 - m02) * inv_s,
            )
        } else {
            let s = (T::one() + m22 - m00 - m11).sqrt();
            let two = T::one() + T::one();
            let inv_s = T::one() / (two * s);
            crate::Quat::from_xyzw(
                (m02 + m20) * inv_s,
                (m12 + m21) * inv_s,
                s / two,
                (m01 - m10) * inv_s,
            )
        };

        (scale, rotation, translation)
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
            x_axis: XYZW::new(
                cos + x * x * one_minus_cos,
                x * y * one_minus_cos + z * sin,
                x * z * one_minus_cos - y * sin,
                T::zero(),
            ),
            y_axis: XYZW::new(
                x * y * one_minus_cos - z * sin,
                cos + y * y * one_minus_cos,
                y * z * one_minus_cos + x * sin,
                T::zero(),
            ),
            z_axis: XYZW::new(
                x * z * one_minus_cos + y * sin,
                y * z * one_minus_cos - x * sin,
                cos + z * z * one_minus_cos,
                T::zero(),
            ),
            w_axis: XYZW::new(T::zero(), T::zero(), T::zero(), T::one()),
        }
    }

    /// 绕 X 轴旋转
    #[inline]
    pub fn from_rotation_x(angle: T) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            x_axis: XYZW::new(T::one(), T::zero(), T::zero(), T::zero()),
            y_axis: XYZW::new(T::zero(), cos, sin, T::zero()),
            z_axis: XYZW::new(T::zero(), SignedScalar::neg(sin), cos, T::zero()),
            w_axis: XYZW::new(T::zero(), T::zero(), T::zero(), T::one()),
        }
    }

    /// 绕 Y 轴旋转
    #[inline]
    pub fn from_rotation_y(angle: T) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            x_axis: XYZW::new(cos, T::zero(), SignedScalar::neg(sin), T::zero()),
            y_axis: XYZW::new(T::zero(), T::one(), T::zero(), T::zero()),
            z_axis: XYZW::new(sin, T::zero(), cos, T::zero()),
            w_axis: XYZW::new(T::zero(), T::zero(), T::zero(), T::one()),
        }
    }

    /// 绕 Z 轴旋转
    #[inline]
    pub fn from_rotation_z(angle: T) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            x_axis: XYZW::new(cos, sin, T::zero(), T::zero()),
            y_axis: XYZW::new(SignedScalar::neg(sin), cos, T::zero(), T::zero()),
            z_axis: XYZW::new(T::zero(), T::zero(), T::one(), T::zero()),
            w_axis: XYZW::new(T::zero(), T::zero(), T::zero(), T::one()),
        }
    }

    /// 透视投影矩阵
    #[inline]
    pub fn perspective_rh(fov_y_radians: T, aspect_ratio: T, z_near: T, z_far: T) -> Self {
        let two = T::one() + T::one();
        let tan_half_fov = (fov_y_radians / two).tan();
        let f = T::one() / tan_half_fov;

        Self {
            x_axis: XYZW::new(f / aspect_ratio, T::zero(), T::zero(), T::zero()),
            y_axis: XYZW::new(T::zero(), f, T::zero(), T::zero()),
            z_axis: XYZW::new(
                T::zero(),
                T::zero(),
                (z_far + z_near) / (z_near - z_far),
                SignedScalar::neg(T::one()),
            ),
            w_axis: XYZW::new(
                T::zero(),
                T::zero(),
                (two * z_far * z_near) / (z_near - z_far),
                T::zero(),
            ),
        }
    }

    /// 正交投影矩阵
    #[inline]
    pub fn orthographic_rh(left: T, right: T, bottom: T, top: T, near: T, far: T) -> Self {
        let two = T::one() + T::one();
        let rcp_width = T::one() / (right - left);
        let rcp_height = T::one() / (top - bottom);
        let rcp_depth = T::one() / (near - far);

        Self {
            x_axis: XYZW::new(two * rcp_width, T::zero(), T::zero(), T::zero()),
            y_axis: XYZW::new(T::zero(), two * rcp_height, T::zero(), T::zero()),
            z_axis: XYZW::new(T::zero(), T::zero(), rcp_depth, T::zero()),
            w_axis: XYZW::new(
                SignedScalar::neg((right + left) * rcp_width),
                SignedScalar::neg((top + bottom) * rcp_height),
                near * rcp_depth,
                T::one(),
            ),
        }
    }

    /// Look-at 视图矩阵（右手坐标系）
    #[inline]
    pub fn look_at_rh(eye: XYZ<T>, target: XYZ<T>, up: XYZ<T>) -> Self {
        let f = (target - eye).normalize();
        let s = f.cross(up).normalize();
        let u = s.cross(f);

        Self {
            x_axis: XYZW::new(s.x, u.x, SignedScalar::neg(f.x), T::zero()),
            y_axis: XYZW::new(s.y, u.y, SignedScalar::neg(f.y), T::zero()),
            z_axis: XYZW::new(s.z, u.z, SignedScalar::neg(f.z), T::zero()),
            w_axis: XYZW::new(
                SignedScalar::neg(s.dot(eye)),
                SignedScalar::neg(u.dot(eye)),
                f.dot(eye),
                T::one(),
            ),
        }
    }

    /// 逆矩阵
    ///
    /// 使用伴随矩阵法计算 4x4 矩阵的逆矩阵。
    ///
    /// # 数学定义
    ///
    /// 逆矩阵 A⁻¹ = adj(A) / det(A)，其中：
    /// - adj(A) 是伴随矩阵（代数余子式矩阵的转置）
    /// - det(A) 是矩阵的行列式
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_core::{Mat4, XYZW};
    ///
    /// let m = Mat4::from_cols(
    ///     XYZW::new(2.0f32, 0.0, 0.0, 0.0),
    ///     XYZW::new(0.0, 3.0f32, 0.0, 0.0),
    ///     XYZW::new(0.0, 0.0, 4.0f32, 0.0),
    ///     XYZW::new(0.0, 0.0, 0.0, 5.0f32),
    /// );
    ///
    /// let inv = m.inverse();
    /// let identity = m * inv;
    ///
    /// // 验证 A * A⁻¹ = I
    /// assert!((identity.x_axis.x - 1.0f32).abs() < 1e-6);
    /// assert!((identity.y_axis.y - 1.0f32).abs() < 1e-6);
    /// assert!((identity.z_axis.z - 1.0f32).abs() < 1e-6);
    /// assert!((identity.w_axis.w - 1.0f32).abs() < 1e-6);
    /// ```
    #[inline]
    pub fn inverse(self) -> Self {
        let m00 = self.x_axis.x;
        let m01 = self.y_axis.x;
        let m02 = self.z_axis.x;
        let m03 = self.w_axis.x;
        let m10 = self.x_axis.y;
        let m11 = self.y_axis.y;
        let m12 = self.z_axis.y;
        let m13 = self.w_axis.y;
        let m20 = self.x_axis.z;
        let m21 = self.y_axis.z;
        let m22 = self.z_axis.z;
        let m23 = self.w_axis.z;
        let m30 = self.x_axis.w;
        let m31 = self.y_axis.w;
        let m32 = self.z_axis.w;
        let m33 = self.w_axis.w;

        let c00 = Self::det3x3([m11, m12, m13, m21, m22, m23, m31, m32, m33]);
        let c01 = -Self::det3x3([m10, m12, m13, m20, m22, m23, m30, m32, m33]);
        let c02 = Self::det3x3([m10, m11, m13, m20, m21, m23, m30, m31, m33]);
        let c03 = -Self::det3x3([m10, m11, m12, m20, m21, m22, m30, m31, m32]);

        let det = m00 * c00 + m01 * c01 + m02 * c02 + m03 * c03;
        let inv_det = T::one() / det;

        let c10 = -Self::det3x3([m01, m02, m03, m21, m22, m23, m31, m32, m33]);
        let c11 = Self::det3x3([m00, m02, m03, m20, m22, m23, m30, m32, m33]);
        let c12 = -Self::det3x3([m00, m01, m03, m20, m21, m23, m30, m31, m33]);
        let c13 = Self::det3x3([m00, m01, m02, m20, m21, m22, m30, m31, m32]);

        let c20 = Self::det3x3([m01, m02, m03, m11, m12, m13, m31, m32, m33]);
        let c21 = -Self::det3x3([m00, m02, m03, m10, m12, m13, m30, m32, m33]);
        let c22 = Self::det3x3([m00, m01, m03, m10, m11, m13, m30, m31, m33]);
        let c23 = -Self::det3x3([m00, m01, m02, m10, m11, m12, m30, m31, m32]);

        let c30 = -Self::det3x3([m01, m02, m03, m11, m12, m13, m21, m22, m23]);
        let c31 = Self::det3x3([m00, m02, m03, m10, m12, m13, m20, m22, m23]);
        let c32 = -Self::det3x3([m00, m01, m03, m10, m11, m13, m20, m21, m23]);
        let c33 = Self::det3x3([m00, m01, m02, m10, m11, m12, m20, m21, m22]);

        Self {
            x_axis: XYZW::new(c00 * inv_det, c01 * inv_det, c02 * inv_det, c03 * inv_det),
            y_axis: XYZW::new(c10 * inv_det, c11 * inv_det, c12 * inv_det, c13 * inv_det),
            z_axis: XYZW::new(c20 * inv_det, c21 * inv_det, c22 * inv_det, c23 * inv_det),
            w_axis: XYZW::new(c30 * inv_det, c31 * inv_det, c32 * inv_det, c33 * inv_det),
        }
    }
}

// 矩阵乘法
impl<T: Scalar> Mul for Mat4<T> {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let a = self;
        let b = rhs;
        Self {
            x_axis: XYZW::new(
                a.x_axis.x * b.x_axis.x
                    + a.y_axis.x * b.x_axis.y
                    + a.z_axis.x * b.x_axis.z
                    + a.w_axis.x * b.x_axis.w,
                a.x_axis.y * b.x_axis.x
                    + a.y_axis.y * b.x_axis.y
                    + a.z_axis.y * b.x_axis.z
                    + a.w_axis.y * b.x_axis.w,
                a.x_axis.z * b.x_axis.x
                    + a.y_axis.z * b.x_axis.y
                    + a.z_axis.z * b.x_axis.z
                    + a.w_axis.z * b.x_axis.w,
                a.x_axis.w * b.x_axis.x
                    + a.y_axis.w * b.x_axis.y
                    + a.z_axis.w * b.x_axis.z
                    + a.w_axis.w * b.x_axis.w,
            ),
            y_axis: XYZW::new(
                a.x_axis.x * b.y_axis.x
                    + a.y_axis.x * b.y_axis.y
                    + a.z_axis.x * b.y_axis.z
                    + a.w_axis.x * b.y_axis.w,
                a.x_axis.y * b.y_axis.x
                    + a.y_axis.y * b.y_axis.y
                    + a.z_axis.y * b.y_axis.z
                    + a.w_axis.y * b.y_axis.w,
                a.x_axis.z * b.y_axis.x
                    + a.y_axis.z * b.y_axis.y
                    + a.z_axis.z * b.y_axis.z
                    + a.w_axis.z * b.y_axis.w,
                a.x_axis.w * b.y_axis.x
                    + a.y_axis.w * b.y_axis.y
                    + a.z_axis.w * b.y_axis.z
                    + a.w_axis.w * b.y_axis.w,
            ),
            z_axis: XYZW::new(
                a.x_axis.x * b.z_axis.x
                    + a.y_axis.x * b.z_axis.y
                    + a.z_axis.x * b.z_axis.z
                    + a.w_axis.x * b.z_axis.w,
                a.x_axis.y * b.z_axis.x
                    + a.y_axis.y * b.z_axis.y
                    + a.z_axis.y * b.z_axis.z
                    + a.w_axis.y * b.z_axis.w,
                a.x_axis.z * b.z_axis.x
                    + a.y_axis.z * b.z_axis.y
                    + a.z_axis.z * b.z_axis.z
                    + a.w_axis.z * b.z_axis.w,
                a.x_axis.w * b.z_axis.x
                    + a.y_axis.w * b.z_axis.y
                    + a.z_axis.w * b.z_axis.z
                    + a.w_axis.w * b.z_axis.w,
            ),
            w_axis: XYZW::new(
                a.x_axis.x * b.w_axis.x
                    + a.y_axis.x * b.w_axis.y
                    + a.z_axis.x * b.w_axis.z
                    + a.w_axis.x * b.w_axis.w,
                a.x_axis.y * b.w_axis.x
                    + a.y_axis.y * b.w_axis.y
                    + a.z_axis.y * b.w_axis.z
                    + a.w_axis.y * b.w_axis.w,
                a.x_axis.z * b.w_axis.x
                    + a.y_axis.z * b.w_axis.y
                    + a.z_axis.z * b.w_axis.z
                    + a.w_axis.z * b.w_axis.w,
                a.x_axis.w * b.w_axis.x
                    + a.y_axis.w * b.w_axis.y
                    + a.z_axis.w * b.w_axis.z
                    + a.w_axis.w * b.w_axis.w,
            ),
        }
    }
}

// 矩阵向量乘法
impl<T: Scalar> Mul<XYZW<T>> for Mat4<T> {
    type Output = XYZW<T>;
    #[inline]
    fn mul(self, rhs: XYZW<T>) -> XYZW<T> {
        XYZW::new(
            self.x_axis.x * rhs.x
                + self.y_axis.x * rhs.y
                + self.z_axis.x * rhs.z
                + self.w_axis.x * rhs.w,
            self.x_axis.y * rhs.x
                + self.y_axis.y * rhs.y
                + self.z_axis.y * rhs.z
                + self.w_axis.y * rhs.w,
            self.x_axis.z * rhs.x
                + self.y_axis.z * rhs.y
                + self.z_axis.z * rhs.z
                + self.w_axis.z * rhs.w,
            self.x_axis.w * rhs.x
                + self.y_axis.w * rhs.y
                + self.z_axis.w * rhs.z
                + self.w_axis.w * rhs.w,
        )
    }
}

// 矩阵加法
impl<T: Scalar> Add for Mat4<T> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self {
            x_axis: self.x_axis + rhs.x_axis,
            y_axis: self.y_axis + rhs.y_axis,
            z_axis: self.z_axis + rhs.z_axis,
            w_axis: self.w_axis + rhs.w_axis,
        }
    }
}

// 矩阵减法
impl<T: Scalar> Sub for Mat4<T> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self {
            x_axis: self.x_axis - rhs.x_axis,
            y_axis: self.y_axis - rhs.y_axis,
            z_axis: self.z_axis - rhs.z_axis,
            w_axis: self.w_axis - rhs.w_axis,
        }
    }
}

// 标量乘法
impl<T: Scalar> Mul<T> for Mat4<T> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self {
            x_axis: self.x_axis * scalar,
            y_axis: self.y_axis * scalar,
            z_axis: self.z_axis * scalar,
            w_axis: self.w_axis * scalar,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let m = Mat4::<f32>::identity();
        let v = XYZW::new(1.0, 2.0, 3.0, 4.0);
        assert_eq!(m * v, v);
    }

    #[test]
    fn test_translation() {
        let m = Mat4::from_translation(XYZ::new(10.0, 20.0, 30.0));
        let v = XYZW::new(1.0, 2.0, 3.0, 1.0);
        let result = m * v;
        assert_eq!(result, XYZW::new(11.0, 22.0, 33.0, 1.0));
    }

    #[test]
    fn test_scale() {
        let m = Mat4::from_scale(XYZ::new(2.0, 3.0, 4.0));
        let v = XYZW::new(1.0, 1.0, 1.0, 1.0);
        assert_eq!(m * v, XYZW::new(2.0, 3.0, 4.0, 1.0));
    }

    #[test]
    fn test_rotation_x() {
        use core::f32::consts::PI;
        let m = Mat4::from_rotation_x(PI / 2.0);
        let v = XYZW::new(0.0, 1.0, 0.0, 1.0);
        let result = m * v;
        assert!(result.x.abs() < 1e-6);
        assert!(result.y.abs() < 1e-6);
        assert!((result.z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_transpose() {
        let m = Mat4::from_cols(
            XYZW::new(1.0, 2.0, 3.0, 4.0),
            XYZW::new(5.0, 6.0, 7.0, 8.0),
            XYZW::new(9.0, 10.0, 11.0, 12.0),
            XYZW::new(13.0, 14.0, 15.0, 16.0),
        );
        let t = m.transpose();
        assert_eq!(t.x_axis, XYZW::new(1.0, 5.0, 9.0, 13.0));
        assert_eq!(t.y_axis, XYZW::new(2.0, 6.0, 10.0, 14.0));
    }

    #[test]
    fn test_f64() {
        let m = Mat4::<f64>::identity();
        let v = XYZW::new(1.0, 2.0, 3.0, 4.0);
        assert_eq!(m * v, v);
    }

    #[test]
    fn test_simd_mul() {
        let m1 = Mat4::from_translation(XYZ::new(1.0, 2.0, 3.0));
        let m2 = Mat4::from_scale(XYZ::new(2.0, 2.0, 2.0));

        let result_scalar = m1 * m2;
        let result_simd = m1.mul_simd(m2);

        // 验证结果一致
        assert!((result_scalar.x_axis.x - result_simd.x_axis.x).abs() < 1e-6);
        assert!((result_scalar.y_axis.y - result_simd.y_axis.y).abs() < 1e-6);
        assert!((result_scalar.z_axis.z - result_simd.z_axis.z).abs() < 1e-6);
    }

    #[test]
    fn test_decompose_transform() {
        use crate::Quat;

        let scale = XYZ::new(2.0, 3.0, 4.0);
        let rotation = Quat::from_axis_angle(XYZ::new(0.0, 1.0, 0.0), core::f32::consts::PI / 4.0);
        let translation = XYZ::new(10.0, 20.0, 30.0);

        let m = Mat4::from_scale_rotation_translation(scale, rotation, translation);
        let (s, r, t) = m.to_scale_rotation_translation();

        // 验证分解结果
        assert!((s.x - scale.x).abs() < 1e-5);
        assert!((s.y - scale.y).abs() < 1e-5);
        assert!((s.z - scale.z).abs() < 1e-5);

        assert!((t.x - translation.x).abs() < 1e-5);
        assert!((t.y - translation.y).abs() < 1e-5);
        assert!((t.z - translation.z).abs() < 1e-5);

        // 四元数可能有符号差异，但表示相同旋转
        let dot = r.x * rotation.x + r.y * rotation.y + r.z * rotation.z + r.w * rotation.w;
        assert!(dot.abs() > 0.999);
    }

    #[test]
    fn test_simd_transpose() {
        let m = Mat4::from_cols(
            XYZW::new(1.0, 2.0, 3.0, 4.0),
            XYZW::new(5.0, 6.0, 7.0, 8.0),
            XYZW::new(9.0, 10.0, 11.0, 12.0),
            XYZW::new(13.0, 14.0, 15.0, 16.0),
        );

        let result_scalar = m.transpose();
        let result_simd = m.transpose_simd();

        assert_eq!(result_scalar.x_axis, result_simd.x_axis);
        assert_eq!(result_scalar.y_axis, result_simd.y_axis);
    }

    #[test]
    fn test_simd_mul_vec() {
        let m = Mat4::from_translation(XYZ::new(10.0, 20.0, 30.0));
        let v = XYZW::new(1.0, 2.0, 3.0, 1.0);

        let result_scalar = m * v;
        let result_simd = m.mul_vec_simd(v);

        assert!((result_scalar.x - result_simd.x).abs() < 1e-6);
        assert!((result_scalar.y - result_simd.y).abs() < 1e-6);
        assert!((result_scalar.z - result_simd.z).abs() < 1e-6);
    }

    // 边界条件测试
    #[test]
    fn test_zero_matrix() {
        let m = Mat4::<f32>::zero();
        let v = XYZW::new(1.0, 2.0, 3.0, 4.0);
        let result = m * v;
        assert_eq!(result, XYZW::new(0.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn test_zero_scale() {
        let m = Mat4::from_scale(XYZ::new(0.0, 0.0, 0.0));
        let v = XYZW::new(1.0, 2.0, 3.0, 1.0);
        let result = m * v;
        assert_eq!(result.x, 0.0);
        assert_eq!(result.y, 0.0);
        assert_eq!(result.z, 0.0);
    }

    #[test]
    fn test_negative_scale() {
        let m = Mat4::from_scale(XYZ::new(-1.0, -2.0, -3.0));
        let v = XYZW::new(1.0, 1.0, 1.0, 1.0);
        let result = m * v;
        assert_eq!(result, XYZW::new(-1.0, -2.0, -3.0, 1.0));
    }

    #[test]
    fn test_very_large_scale() {
        let m = Mat4::from_scale(XYZ::new(1e10, 1e10, 1e10));
        let v = XYZW::new(1.0, 1.0, 1.0, 1.0);
        let result = m * v;
        assert!((result.x - 1e10).abs() < 1e4);
        assert!((result.y - 1e10).abs() < 1e4);
        assert!((result.z - 1e10).abs() < 1e4);
    }

    #[test]
    fn test_very_small_scale() {
        let m = Mat4::from_scale(XYZ::new(1e-10, 1e-10, 1e-10));
        let v = XYZW::new(1.0, 1.0, 1.0, 1.0);
        let result = m * v;
        assert!(result.x.abs() < 1e-9);
        assert!(result.y.abs() < 1e-9);
        assert!(result.z.abs() < 1e-9);
    }

    #[test]
    fn test_zero_translation() {
        let m = Mat4::from_translation(XYZ::new(0.0, 0.0, 0.0));
        let v = XYZW::new(1.0, 2.0, 3.0, 1.0);
        let result = m * v;
        assert_eq!(result, v);
    }

    #[test]
    fn test_very_large_translation() {
        let m = Mat4::from_translation(XYZ::new(1e10, 1e10, 1e10));
        let v = XYZW::new(1.0, 2.0, 3.0, 1.0);
        let result = m * v;
        assert!((result.x - 1e10 - 1.0).abs() < 1e4);
        assert!((result.y - 1e10 - 2.0).abs() < 1e4);
        assert!((result.z - 1e10 - 3.0).abs() < 1e4);
    }

    #[test]
    fn test_matrix_add_zero() {
        let m = Mat4::from_scale(XYZ::new(2.0, 3.0, 4.0));
        let zero = Mat4::<f32>::zero();
        let result = m + zero;
        assert_eq!(result, m);
    }

    #[test]
    fn test_matrix_sub_self() {
        let m = Mat4::from_scale(XYZ::new(2.0, 3.0, 4.0));
        let result = m - m;
        assert_eq!(result, Mat4::zero());
    }

    #[test]
    fn test_matrix_mul_zero_scalar() {
        let m = Mat4::from_scale(XYZ::new(2.0, 3.0, 4.0));
        let result = m * 0.0;
        assert_eq!(result, Mat4::zero());
    }

    #[test]
    fn test_transpose_identity() {
        let m = Mat4::<f32>::identity();
        let result = m.transpose();
        assert_eq!(result, m);
    }

    #[test]
    fn test_transpose_twice() {
        let m = Mat4::from_cols(
            XYZW::new(1.0, 2.0, 3.0, 4.0),
            XYZW::new(5.0, 6.0, 7.0, 8.0),
            XYZW::new(9.0, 10.0, 11.0, 12.0),
            XYZW::new(13.0, 14.0, 15.0, 16.0),
        );
        let result = m.transpose().transpose();
        assert_eq!(result, m);
    }

    #[test]
    fn test_mul_identity() {
        let m = Mat4::from_scale(XYZ::new(2.0, 3.0, 4.0));
        let identity = Mat4::<f32>::identity();
        let result = m * identity;
        assert_eq!(result.x_axis, m.x_axis);
        assert_eq!(result.y_axis, m.y_axis);
        assert_eq!(result.z_axis, m.z_axis);
        assert_eq!(result.w_axis, m.w_axis);
    }

    #[test]
    fn test_zero_vector() {
        let m = Mat4::from_scale(XYZ::new(2.0, 3.0, 4.0));
        let v = XYZW::new(0.0, 0.0, 0.0, 0.0);
        let result = m * v;
        assert_eq!(result, XYZW::new(0.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn test_determinant_identity() {
        let m = Mat4::<f32>::identity();
        assert!((m.determinant() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_determinant_diagonal() {
        let m = Mat4::from_cols(
            XYZW::new(2.0, 0.0, 0.0, 0.0),
            XYZW::new(0.0, 3.0, 0.0, 0.0),
            XYZW::new(0.0, 0.0, 4.0, 0.0),
            XYZW::new(0.0, 0.0, 0.0, 5.0),
        );
        assert!((m.determinant() - 2.0 * 3.0 * 4.0 * 5.0).abs() < 1e-6);
    }

    #[test]
    fn test_determinant_negative() {
        let m = Mat4::from_cols(
            XYZW::new(-1.0, 0.0, 0.0, 0.0),
            XYZW::new(0.0, 1.0, 0.0, 0.0),
            XYZW::new(0.0, 0.0, 1.0, 0.0),
            XYZW::new(0.0, 0.0, 0.0, 1.0),
        );
        assert!((m.determinant() + 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_determinant_f64() {
        let m = Mat4::<f64>::identity();
        assert!((m.determinant() - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_inverse_identity() {
        let m = Mat4::<f32>::identity();
        let inv = m.inverse();
        assert!((inv.x_axis.x - 1.0).abs() < 1e-6);
        assert!((inv.y_axis.y - 1.0).abs() < 1e-6);
        assert!((inv.z_axis.z - 1.0).abs() < 1e-6);
        assert!((inv.w_axis.w - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_inverse_diagonal() {
        let m = Mat4::from_cols(
            XYZW::new(2.0, 0.0, 0.0, 0.0),
            XYZW::new(0.0, 3.0, 0.0, 0.0),
            XYZW::new(0.0, 0.0, 4.0, 0.0),
            XYZW::new(0.0, 0.0, 0.0, 5.0),
        );
        let inv = m.inverse();
        assert!((inv.x_axis.x - 0.5).abs() < 1e-6);
        assert!((inv.y_axis.y - 1.0 / 3.0).abs() < 1e-6);
        assert!((inv.z_axis.z - 0.25).abs() < 1e-6);
        assert!((inv.w_axis.w - 0.2).abs() < 1e-6);
    }

    #[test]
    fn test_inverse_multiply() {
        let m = Mat4::from_cols(
            XYZW::new(1.0, 0.0, 0.0, 0.0),
            XYZW::new(2.0, 1.0, 0.0, 0.0),
            XYZW::new(0.0, 3.0, 1.0, 0.0),
            XYZW::new(0.0, 0.0, 4.0, 1.0),
        );
        let inv = m.inverse();
        let identity = m * inv;
        assert!((identity.x_axis.x - 1.0).abs() < 1e-5);
        assert!((identity.y_axis.y - 1.0).abs() < 1e-5);
        assert!((identity.z_axis.z - 1.0).abs() < 1e-5);
        assert!((identity.w_axis.w - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_inverse_f64() {
        let m = Mat4::<f64>::identity();
        let inv = m.inverse();
        assert!((inv.x_axis.x - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_inverse_twice() {
        let m = Mat4::from_cols(
            XYZW::new(2.0, 0.0, 0.0, 0.0),
            XYZW::new(0.0, 3.0, 0.0, 0.0),
            XYZW::new(0.0, 0.0, 4.0, 0.0),
            XYZW::new(0.0, 0.0, 0.0, 5.0),
        );
        let inv_inv = m.inverse().inverse();
        assert!((inv_inv.x_axis.x - m.x_axis.x).abs() < 1e-6);
        assert!((inv_inv.y_axis.y - m.y_axis.y).abs() < 1e-6);
        assert!((inv_inv.z_axis.z - m.z_axis.z).abs() < 1e-6);
        assert!((inv_inv.w_axis.w - m.w_axis.w).abs() < 1e-6);
    }
}
