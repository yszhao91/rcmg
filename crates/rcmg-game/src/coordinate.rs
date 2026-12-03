//! 坐标系转换模块
//!
//! 提供各种坐标系之间的转换

use crate::{Mat4, Vec2, Vec3, Vec4};

/// 视口矩形
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub min_depth: f32,
    pub max_depth: f32,
}

impl Viewport {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            min_depth: 0.0,
            max_depth: 1.0,
        }
    }
}

/// 世界坐标转屏幕坐标
///
/// # 参数
///
/// - `world_pos`: 世界空间坐标
/// - `view_proj`: 视图投影矩阵（projection * view）
/// - `viewport`: 视口
///
/// # 返回
///
/// (屏幕 x, 屏幕 y, 深度)
///
/// # 示例
///
/// ```
/// use rcmg_game::coordinate::*;
/// use rcmg_game::{Vec3, Mat4};
///
/// let world_pos = Vec3::new(0.0, 0.0, -10.0);
/// let view_proj = Mat4::identity();
/// let viewport = Viewport::new(0.0, 0.0, 1920.0, 1080.0);
///
/// let (screen_x, screen_y, depth) = world_to_screen(world_pos, view_proj, viewport);
/// ```
pub fn world_to_screen(world_pos: Vec3, view_proj: Mat4, viewport: Viewport) -> (f32, f32, f32) {
    // 转换到裁剪空间
    let clip_pos = view_proj * Vec4::new(world_pos.x, world_pos.y, world_pos.z, 1.0);

    // 透视除法
    let ndc = Vec3::new(
        clip_pos.x / clip_pos.w,
        clip_pos.y / clip_pos.w,
        clip_pos.z / clip_pos.w,
    );

    // NDC [-1, 1] 转屏幕坐标
    let screen_x = viewport.x + viewport.width * (ndc.x + 1.0) * 0.5;
    let screen_y = viewport.y + viewport.height * (1.0 - (ndc.y + 1.0) * 0.5); // Y 轴翻转
    let depth =
        viewport.min_depth + (viewport.max_depth - viewport.min_depth) * (ndc.z + 1.0) * 0.5;

    (screen_x, screen_y, depth)
}

/// 屏幕坐标转世界坐标
///
/// # 参数
///
/// - `screen_pos`: 屏幕坐标 (x, y)
/// - `depth`: 深度值 [0, 1]
/// - `inv_view_proj`: 逆视图投影矩阵
/// - `viewport`: 视口
///
/// # 返回
///
/// 世界空间坐标
///
/// # 示例
///
/// ```
/// use rcmg_game::coordinate::*;
/// use rcmg_game::{Vec2, Vec3, Mat4};
///
/// let screen_pos = Vec2::new(960.0, 540.0);
/// let depth = 0.5;
/// let inv_view_proj = Mat4::identity();
/// let viewport = Viewport::new(0.0, 0.0, 1920.0, 1080.0);
///
/// let world_pos = screen_to_world(screen_pos, depth, inv_view_proj, viewport);
/// ```
pub fn screen_to_world(
    screen_pos: Vec2,
    depth: f32,
    inv_view_proj: Mat4,
    viewport: Viewport,
) -> Vec3 {
    // 屏幕坐标转 NDC
    let ndc_x = (screen_pos.x - viewport.x) / viewport.width * 2.0 - 1.0;
    let ndc_y = 1.0 - (screen_pos.y - viewport.y) / viewport.height * 2.0; // Y 轴翻转
    let ndc_z =
        (depth - viewport.min_depth) / (viewport.max_depth - viewport.min_depth) * 2.0 - 1.0;

    // NDC 转裁剪空间
    let clip_pos = Vec4::new(ndc_x, ndc_y, ndc_z, 1.0);

    // 逆投影
    let world_pos = inv_view_proj * clip_pos;

    // 透视除法
    Vec3::new(
        world_pos.x / world_pos.w,
        world_pos.y / world_pos.w,
        world_pos.z / world_pos.w,
    )
}

/// 笛卡尔坐标转球坐标
///
/// # 参数
///
/// - `pos`: 笛卡尔坐标 (x, y, z)
///
/// # 返回
///
/// (r, theta, phi)
/// - r: 半径
/// - theta: 方位角 [0, 2π]（绕 Y 轴）
/// - phi: 极角 [0, π]（从 Y 轴向下）
///
/// # 示例
///
/// ```
/// use rcmg_game::coordinate::cartesian_to_spherical;
/// use rcmg_game::Vec3;
///
/// let pos = Vec3::new(1.0, 0.0, 0.0);
/// let (r, theta, phi) = cartesian_to_spherical(pos);
/// ```
pub fn cartesian_to_spherical(pos: Vec3) -> (f32, f32, f32) {
    let r = pos.length();

    if r < 1e-6 {
        return (0.0, 0.0, 0.0);
    }

    let theta = pos.z.atan2(pos.x); // 方位角
    let phi = (pos.y / r).acos(); // 极角

    (r, theta, phi)
}

/// 球坐标转笛卡尔坐标
///
/// # 参数
///
/// - `r`: 半径
/// - `theta`: 方位角 [0, 2π]
/// - `phi`: 极角 [0, π]
///
/// # 返回
///
/// 笛卡尔坐标 (x, y, z)
///
/// # 示例
///
/// ```
/// use rcmg_game::coordinate::spherical_to_cartesian;
///
/// let r = 1.0;
/// let theta = std::f32::consts::FRAC_PI_4;
/// let phi = std::f32::consts::FRAC_PI_2;
///
/// let pos = spherical_to_cartesian(r, theta, phi);
/// ```
pub fn spherical_to_cartesian(r: f32, theta: f32, phi: f32) -> Vec3 {
    let sin_phi = phi.sin();
    Vec3::new(
        r * sin_phi * theta.cos(),
        r * phi.cos(),
        r * sin_phi * theta.sin(),
    )
}

/// 笛卡尔坐标转圆柱坐标
///
/// # 参数
///
/// - `pos`: 笛卡尔坐标 (x, y, z)
///
/// # 返回
///
/// (rho, phi, z)
/// - rho: 径向距离
/// - phi: 方位角 [0, 2π]
/// - z: 高度
pub fn cartesian_to_cylindrical(pos: Vec3) -> (f32, f32, f32) {
    let rho = (pos.x * pos.x + pos.z * pos.z).sqrt();
    let phi = pos.z.atan2(pos.x);
    (rho, phi, pos.y)
}

/// 圆柱坐标转笛卡尔坐标
///
/// # 参数
///
/// - `rho`: 径向距离
/// - `phi`: 方位角 [0, 2π]
/// - `z`: 高度
///
/// # 返回
///
/// 笛卡尔坐标 (x, y, z)
pub fn cylindrical_to_cartesian(rho: f32, phi: f32, z: f32) -> Vec3 {
    Vec3::new(rho * phi.cos(), z, rho * phi.sin())
}

/// 极坐标转笛卡尔坐标（2D）
///
/// # 参数
///
/// - `r`: 半径
/// - `theta`: 角度（弧度）
///
/// # 返回
///
/// 笛卡尔坐标 (x, y)
pub fn polar_to_cartesian(r: f32, theta: f32) -> Vec2 {
    Vec2::new(r * theta.cos(), r * theta.sin())
}

/// 笛卡尔坐标转极坐标（2D）
///
/// # 参数
///
/// - `pos`: 笛卡尔坐标 (x, y)
///
/// # 返回
///
/// (r, theta)
/// - r: 半径
/// - theta: 角度（弧度）
pub fn cartesian_to_polar(pos: Vec2) -> (f32, f32) {
    let r = pos.length();
    let theta = pos.y.atan2(pos.x);
    (r, theta)
}

/// 屏幕空间射线（用于拾取）
///
/// # 参数
///
/// - `screen_pos`: 屏幕坐标
/// - `inv_view_proj`: 逆视图投影矩阵
/// - `viewport`: 视口
///
/// # 返回
///
/// (射线起点, 射线方向)
pub fn screen_to_ray(screen_pos: Vec2, inv_view_proj: Mat4, viewport: Viewport) -> (Vec3, Vec3) {
    let near_point = screen_to_world(screen_pos, 0.0, inv_view_proj, viewport);
    let far_point = screen_to_world(screen_pos, 1.0, inv_view_proj, viewport);

    let direction = (far_point - near_point).normalize();

    (near_point, direction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spherical_conversion() {
        let pos = Vec3::new(1.0, 0.0, 0.0);
        let (r, theta, phi) = cartesian_to_spherical(pos);

        assert!((r - 1.0).abs() < 1e-5);
        assert!((phi - std::f32::consts::FRAC_PI_2).abs() < 1e-5);

        let back = spherical_to_cartesian(r, theta, phi);
        assert!((back.x - pos.x).abs() < 1e-5);
        assert!((back.y - pos.y).abs() < 1e-5);
        assert!((back.z - pos.z).abs() < 1e-5);
    }

    #[test]
    fn test_cylindrical_conversion() {
        let pos = Vec3::new(1.0, 2.0, 0.0);
        let (rho, phi, z) = cartesian_to_cylindrical(pos);

        assert!((rho - 1.0).abs() < 1e-5);
        assert!((z - 2.0).abs() < 1e-5);

        let back = cylindrical_to_cartesian(rho, phi, z);
        assert!((back.x - pos.x).abs() < 1e-5);
        assert!((back.y - pos.y).abs() < 1e-5);
        assert!((back.z - pos.z).abs() < 1e-5);
    }

    #[test]
    fn test_polar_conversion() {
        let pos = Vec2::new(1.0, 0.0);
        let (r, theta) = cartesian_to_polar(pos);

        assert!((r - 1.0).abs() < 1e-5);
        assert!(theta.abs() < 1e-5);

        let back = polar_to_cartesian(r, theta);
        assert!((back.x - pos.x).abs() < 1e-5);
        assert!((back.y - pos.y).abs() < 1e-5);
    }

    #[test]
    fn test_world_screen_conversion() {
        let viewport = Viewport::new(0.0, 0.0, 1920.0, 1080.0);
        let view_proj = Mat4::identity();

        let world_pos = Vec3::ZERO;
        let (screen_x, screen_y, _depth) = world_to_screen(world_pos, view_proj, viewport);

        // 原点应该在屏幕中心
        assert!((screen_x - 960.0).abs() < 1.0);
        assert!((screen_y - 540.0).abs() < 1.0);
    }
}
