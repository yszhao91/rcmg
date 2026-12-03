//! 相机模块
//!
//! 提供透视相机和正交相机的投影矩阵计算。

use crate::{Mat4, Vec3};

/// 透视相机
///
/// # 示例
///
/// ```
/// use rcmg_game::camera::PerspectiveCamera;
///
/// let camera = PerspectiveCamera::new(
///     std::f32::consts::FRAC_PI_4, // 45 度 FOV
///     16.0 / 9.0,                  // 宽高比
///     0.1,                         // 近平面
///     1000.0,                      // 远平面
/// );
///
/// let projection = camera.projection_matrix();
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PerspectiveCamera {
    /// 垂直视场角（弧度）
    pub fov_y: f32,
    /// 宽高比（width / height）
    pub aspect: f32,
    /// 近平面距离
    pub near: f32,
    /// 远平面距离
    pub far: f32,
}

impl PerspectiveCamera {
    /// 创建透视相机
    #[inline]
    pub fn new(fov_y: f32, aspect: f32, near: f32, far: f32) -> Self {
        Self {
            fov_y,
            aspect,
            near,
            far,
        }
    }

    /// 计算透视投影矩阵（右手坐标系，Z 轴指向屏幕外）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_game::camera::PerspectiveCamera;
    ///
    /// let camera = PerspectiveCamera::new(
    ///     std::f32::consts::FRAC_PI_4,
    ///     16.0 / 9.0,
    ///     0.1,
    ///     1000.0,
    /// );
    ///
    /// let proj = camera.projection_matrix();
    /// ```
    pub fn projection_matrix(&self) -> Mat4 {
        let tan_half_fov = (self.fov_y * 0.5).tan();
        let f = 1.0 / tan_half_fov;

        let a = f / self.aspect;
        let b = f;
        let c = (self.far + self.near) / (self.near - self.far);
        let d = (2.0 * self.far * self.near) / (self.near - self.far);

        Mat4::from_cols(
            crate::Vec4::new(a, 0.0, 0.0, 0.0),
            crate::Vec4::new(0.0, b, 0.0, 0.0),
            crate::Vec4::new(0.0, 0.0, c, -1.0),
            crate::Vec4::new(0.0, 0.0, d, 0.0),
        )
    }

    /// 计算视图矩阵（look_at）
    ///
    /// # 参数
    ///
    /// - `eye`: 相机位置
    /// - `target`: 目标位置
    /// - `up`: 上方向
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_game::camera::PerspectiveCamera;
    /// use rcmg_game::Vec3;
    ///
    /// let camera = PerspectiveCamera::new(
    ///     std::f32::consts::FRAC_PI_4,
    ///     16.0 / 9.0,
    ///     0.1,
    ///     1000.0,
    /// );
    ///
    /// let view = PerspectiveCamera::look_at(
    ///     Vec3::new(0.0, 0.0, 5.0),
    ///     Vec3::ZERO,
    ///     Vec3::Y,
    /// );
    /// ```
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
        let forward = (target - eye).normalize();
        let right = forward.cross(up).normalize();
        let up = right.cross(forward);

        Mat4::from_cols(
            crate::Vec4::new(right.x, up.x, -forward.x, 0.0),
            crate::Vec4::new(right.y, up.y, -forward.y, 0.0),
            crate::Vec4::new(right.z, up.z, -forward.z, 0.0),
            crate::Vec4::new(-right.dot(eye), -up.dot(eye), forward.dot(eye), 1.0),
        )
    }
}

/// 正交相机
///
/// # 示例
///
/// ```
/// use rcmg_game::camera::OrthographicCamera;
///
/// let camera = OrthographicCamera::new(
///     -10.0, 10.0,  // left, right
///     -10.0, 10.0,  // bottom, top
///     0.1, 1000.0,  // near, far
/// );
///
/// let projection = camera.projection_matrix();
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrthographicCamera {
    /// 左边界
    pub left: f32,
    /// 右边界
    pub right: f32,
    /// 下边界
    pub bottom: f32,
    /// 上边界
    pub top: f32,
    /// 近平面
    pub near: f32,
    /// 远平面
    pub far: f32,
}

impl OrthographicCamera {
    /// 创建正交相机
    #[inline]
    pub fn new(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
        Self {
            left,
            right,
            bottom,
            top,
            near,
            far,
        }
    }

    /// 计算正交投影矩阵
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_game::camera::OrthographicCamera;
    ///
    /// let camera = OrthographicCamera::new(
    ///     -10.0, 10.0,
    ///     -10.0, 10.0,
    ///     0.1, 1000.0,
    /// );
    ///
    /// let proj = camera.projection_matrix();
    /// ```
    pub fn projection_matrix(&self) -> Mat4 {
        let width = self.right - self.left;
        let height = self.top - self.bottom;
        let depth = self.far - self.near;

        let a = 2.0 / width;
        let b = 2.0 / height;
        let c = -2.0 / depth;

        let tx = -(self.right + self.left) / width;
        let ty = -(self.top + self.bottom) / height;
        let tz = -(self.far + self.near) / depth;

        Mat4::from_cols(
            crate::Vec4::new(a, 0.0, 0.0, 0.0),
            crate::Vec4::new(0.0, b, 0.0, 0.0),
            crate::Vec4::new(0.0, 0.0, c, 0.0),
            crate::Vec4::new(tx, ty, tz, 1.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perspective_camera() {
        let camera = PerspectiveCamera::new(std::f32::consts::FRAC_PI_4, 16.0 / 9.0, 0.1, 1000.0);

        let proj = camera.projection_matrix();
        // 验证投影矩阵不是零矩阵
        assert!(proj.x_axis.x != 0.0);
    }

    #[test]
    fn test_look_at() {
        let view = PerspectiveCamera::look_at(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y);

        // 验证视图矩阵不是零矩阵
        assert!(view.x_axis.x != 0.0);
    }

    #[test]
    fn test_orthographic_camera() {
        let camera = OrthographicCamera::new(-10.0, 10.0, -10.0, 10.0, 0.1, 1000.0);

        let proj = camera.projection_matrix();
        // 验证投影矩阵不是零矩阵
        assert!(proj.x_axis.x != 0.0);
    }
}
