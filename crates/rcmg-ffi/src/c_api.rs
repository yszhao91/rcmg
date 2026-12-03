//! C ABI 导出
//!
//! 为 C/C++ 提供稳定的 ABI 接口。

use rcmg_core::{Mat4, Quat, XYZ, XYZW};

/// C 兼容的 3D 向量
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct CVec3 {
    /// X 分量
    pub x: f32,
    /// Y 分量
    pub y: f32,
    /// Z 分量
    pub z: f32,
}

impl From<XYZ<f32>> for CVec3 {
    fn from(v: XYZ<f32>) -> Self {
        Self {
            x: v.x,
            y: v.y,
            z: v.z,
        }
    }
}

impl From<CVec3> for XYZ<f32> {
    fn from(v: CVec3) -> Self {
        XYZ::new(v.x, v.y, v.z)
    }
}

/// C 兼容的 4D 向量
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct CVec4 {
    /// X 分量
    pub x: f32,
    /// Y 分量
    pub y: f32,
    /// Z 分量
    pub z: f32,
    /// W 分量
    pub w: f32,
}

impl From<XYZW<f32>> for CVec4 {
    fn from(v: XYZW<f32>) -> Self {
        Self {
            x: v.x,
            y: v.y,
            z: v.z,
            w: v.w,
        }
    }
}

impl From<CVec4> for XYZW<f32> {
    fn from(v: CVec4) -> Self {
        XYZW::new(v.x, v.y, v.z, v.w)
    }
}

/// C 兼容的四元数
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct CQuat {
    /// X 分量
    pub x: f32,
    /// Y 分量
    pub y: f32,
    /// Z 分量
    pub z: f32,
    /// W 分量
    pub w: f32,
}

impl From<Quat<f32>> for CQuat {
    fn from(q: Quat<f32>) -> Self {
        Self {
            x: q.x,
            y: q.y,
            z: q.z,
            w: q.w,
        }
    }
}

impl From<CQuat> for Quat<f32> {
    fn from(q: CQuat) -> Self {
        Quat::from_xyzw(q.x, q.y, q.z, q.w)
    }
}

/// C 兼容的 4x4 矩阵（列主序）
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct CMat4 {
    /// 矩阵数据（列主序，16 个元素）
    pub data: [f32; 16],
}

impl From<Mat4<f32>> for CMat4 {
    fn from(m: Mat4<f32>) -> Self {
        Self {
            data: [
                m.x_axis.x, m.x_axis.y, m.x_axis.z, m.x_axis.w, m.y_axis.x, m.y_axis.y, m.y_axis.z,
                m.y_axis.w, m.z_axis.x, m.z_axis.y, m.z_axis.z, m.z_axis.w, m.w_axis.x, m.w_axis.y,
                m.w_axis.z, m.w_axis.w,
            ],
        }
    }
}

impl From<CMat4> for Mat4<f32> {
    fn from(m: CMat4) -> Self {
        Mat4::from_cols(
            XYZW::new(m.data[0], m.data[1], m.data[2], m.data[3]),
            XYZW::new(m.data[4], m.data[5], m.data[6], m.data[7]),
            XYZW::new(m.data[8], m.data[9], m.data[10], m.data[11]),
            XYZW::new(m.data[12], m.data[13], m.data[14], m.data[15]),
        )
    }
}

// ============================================================================
// C API 函数
// ============================================================================

/// 创建 3D 向量
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_vec3_new(x: f32, y: f32, z: f32) -> CVec3 {
    CVec3 { x, y, z }
}

/// 向量加法
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_vec3_add(a: CVec3, b: CVec3) -> CVec3 {
    let result: XYZ<f32> = XYZ::from(a) + XYZ::from(b);
    result.into()
}

/// 向量减法
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_vec3_sub(a: CVec3, b: CVec3) -> CVec3 {
    let result: XYZ<f32> = XYZ::from(a) - XYZ::from(b);
    result.into()
}

/// 向量点积
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_vec3_dot(a: CVec3, b: CVec3) -> f32 {
    XYZ::from(a).dot(XYZ::from(b))
}

/// 向量叉积
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_vec3_cross(a: CVec3, b: CVec3) -> CVec3 {
    let result = XYZ::from(a).cross(XYZ::from(b));
    result.into()
}

/// 向量长度
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_vec3_length(v: CVec3) -> f32 {
    XYZ::from(v).length()
}

/// 向量归一化
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_vec3_normalize(v: CVec3) -> CVec3 {
    let result = XYZ::from(v).normalize();
    result.into()
}

/// 创建单位四元数
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_quat_identity() -> CQuat {
    Quat::<f32>::identity().into()
}

/// 从轴角创建四元数
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_quat_from_axis_angle(axis: CVec3, angle: f32) -> CQuat {
    let result = Quat::from_axis_angle(XYZ::from(axis), angle);
    result.into()
}

/// 四元数乘法
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_quat_mul(a: CQuat, b: CQuat) -> CQuat {
    let result = Quat::from(a) * Quat::from(b);
    result.into()
}

/// 四元数旋转向量
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_quat_rotate_vec3(q: CQuat, v: CVec3) -> CVec3 {
    let result = Quat::from(q).mul_vec3(XYZ::from(v));
    result.into()
}

/// 创建单位矩阵
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_mat4_identity() -> CMat4 {
    Mat4::<f32>::identity().into()
}

/// 创建平移矩阵
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_mat4_translation(x: f32, y: f32, z: f32) -> CMat4 {
    Mat4::from_translation(XYZ::new(x, y, z)).into()
}

/// 创建缩放矩阵
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_mat4_scale(x: f32, y: f32, z: f32) -> CMat4 {
    Mat4::from_scale(XYZ::new(x, y, z)).into()
}

/// 矩阵乘法
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_mat4_mul(a: CMat4, b: CMat4) -> CMat4 {
    let result = Mat4::from(a) * Mat4::from(b);
    result.into()
}

/// 矩阵向量乘法
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_mat4_mul_vec4(m: CMat4, v: CVec4) -> CVec4 {
    let result = Mat4::from(m) * XYZW::from(v);
    result.into()
}

/// 矩阵转置
#[unsafe(no_mangle)]
pub extern "C" fn rcmg_mat4_transpose(m: CMat4) -> CMat4 {
    Mat4::from(m).transpose().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec3_conversion() {
        let v = XYZ::new(1.0, 2.0, 3.0);
        let cv: CVec3 = v.into();
        let v2: XYZ<f32> = cv.into();
        assert_eq!(v, v2);
    }

    #[test]
    fn test_vec3_add() {
        let a = rcmg_vec3_new(1.0, 2.0, 3.0);
        let b = rcmg_vec3_new(4.0, 5.0, 6.0);
        let c = rcmg_vec3_add(a, b);
        assert_eq!(c.x, 5.0);
        assert_eq!(c.y, 7.0);
        assert_eq!(c.z, 9.0);
    }

    #[test]
    fn test_vec3_dot() {
        let a = rcmg_vec3_new(1.0, 0.0, 0.0);
        let b = rcmg_vec3_new(0.0, 1.0, 0.0);
        let dot = rcmg_vec3_dot(a, b);
        assert_eq!(dot, 0.0);
    }

    #[test]
    fn test_vec3_cross() {
        let a = rcmg_vec3_new(1.0, 0.0, 0.0);
        let b = rcmg_vec3_new(0.0, 1.0, 0.0);
        let c = rcmg_vec3_cross(a, b);
        assert_eq!(c.x, 0.0);
        assert_eq!(c.y, 0.0);
        assert_eq!(c.z, 1.0);
    }

    #[test]
    fn test_quat_identity() {
        let q = rcmg_quat_identity();
        assert_eq!(q.x, 0.0);
        assert_eq!(q.y, 0.0);
        assert_eq!(q.z, 0.0);
        assert_eq!(q.w, 1.0);
    }

    #[test]
    fn test_mat4_identity() {
        let m = rcmg_mat4_identity();
        assert_eq!(m.data[0], 1.0);
        assert_eq!(m.data[5], 1.0);
        assert_eq!(m.data[10], 1.0);
        assert_eq!(m.data[15], 1.0);
    }

    #[test]
    fn test_mat4_mul() {
        let a = rcmg_mat4_identity();
        let b = rcmg_mat4_identity();
        let c = rcmg_mat4_mul(a, b);
        assert_eq!(c.data[0], 1.0);
        assert_eq!(c.data[5], 1.0);
    }
}
