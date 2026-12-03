//! 惯性张量表示与计算
//!
//! 提供完整的 3x3 惯性张量支持，替代简化的对角矩阵

#![allow(clippy::assign_op_pattern)]

use rcmg_core::{Mat3, Quat, XYZ};

/// 3x3 惯性张量
///
/// 表示刚体的转动惯量，是一个对称正定矩阵
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InertiaTensor {
    /// 惯性张量矩阵（3x3）
    pub matrix: Mat3<f32>,
}

impl InertiaTensor {
    /// 创建新的惯性张量
    pub fn new(matrix: Mat3<f32>) -> Self {
        Self { matrix }
    }

    /// 从对角元素创建（简化情况）
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_constraints::inertia::InertiaTensor;
    ///
    /// let inertia = InertiaTensor::from_diagonal(1.0, 2.0, 3.0);
    /// ```
    pub fn from_diagonal(ixx: f32, iyy: f32, izz: f32) -> Self {
        Self {
            matrix: Mat3::from_diagonal(XYZ::new(ixx, iyy, izz)),
        }
    }

    /// 创建单位惯性张量
    pub fn identity() -> Self {
        Self {
            matrix: Mat3::IDENTITY,
        }
    }

    /// 创建零惯性张量（无限惯性，静态物体）
    pub fn zero() -> Self {
        Self { matrix: Mat3::ZERO }
    }

    /// 计算逆惯性张量
    ///
    /// 使用 3x3 矩阵求逆
    pub fn inverse(&self) -> Self {
        Self {
            matrix: self.matrix.inverse(),
        }
    }

    /// 变换到世界空间
    ///
    /// I_world = R * I_local * R^T
    ///
    /// 其中 R 是旋转矩阵
    pub fn transform(&self, rotation: Quat<f32>) -> Self {
        let rot_mat = Mat3::from_quat(rotation);
        let rot_mat_t = rot_mat.transpose();
        Self {
            matrix: rot_mat * self.matrix * rot_mat_t,
        }
    }

    /// 计算角动量
    ///
    /// L = I * ω
    pub fn angular_momentum(&self, angular_velocity: XYZ<f32>) -> XYZ<f32> {
        self.matrix * angular_velocity
    }

    /// 计算角速度
    ///
    /// ω = I^-1 * L
    pub fn angular_velocity(&self, angular_momentum: XYZ<f32>) -> XYZ<f32> {
        let inv = self.inverse();
        inv.matrix * angular_momentum
    }

    /// 应用角冲量
    ///
    /// Δω = I^-1 * J
    pub fn apply_angular_impulse(&self, impulse: XYZ<f32>) -> XYZ<f32> {
        let inv = self.inverse();
        inv.matrix * impulse
    }

    /// 计算长方体的惯性张量
    ///
    /// # Arguments
    ///
    /// * `mass` - 质量
    /// * `width` - 宽度（x 方向）
    /// * `height` - 高度（y 方向）
    /// * `depth` - 深度（z 方向）
    pub fn box_inertia(mass: f32, width: f32, height: f32, depth: f32) -> Self {
        let ixx = mass * (height * height + depth * depth) / 12.0;
        let iyy = mass * (width * width + depth * depth) / 12.0;
        let izz = mass * (width * width + height * height) / 12.0;
        Self::from_diagonal(ixx, iyy, izz)
    }

    /// 计算球体的惯性张量
    ///
    /// # Arguments
    ///
    /// * `mass` - 质量
    /// * `radius` - 半径
    pub fn sphere_inertia(mass: f32, radius: f32) -> Self {
        let i = 0.4 * mass * radius * radius;
        Self::from_diagonal(i, i, i)
    }

    /// 计算圆柱体的惯性张量（沿 y 轴）
    ///
    /// # Arguments
    ///
    /// * `mass` - 质量
    /// * `radius` - 半径
    /// * `height` - 高度
    pub fn cylinder_inertia(mass: f32, radius: f32, height: f32) -> Self {
        let ixx = mass * (3.0 * radius * radius + height * height) / 12.0;
        let iyy = 0.5 * mass * radius * radius;
        let izz = ixx;
        Self::from_diagonal(ixx, iyy, izz)
    }

    /// 检查是否为对角矩阵
    pub fn is_diagonal(&self) -> bool {
        let m = &self.matrix;
        m.x_axis.y.abs() < 1e-6
            && m.x_axis.z.abs() < 1e-6
            && m.y_axis.x.abs() < 1e-6
            && m.y_axis.z.abs() < 1e-6
            && m.z_axis.x.abs() < 1e-6
            && m.z_axis.y.abs() < 1e-6
    }

    /// 提取对角元素（仅当为对角矩阵时有效）
    pub fn diagonal(&self) -> XYZ<f32> {
        XYZ::new(
            self.matrix.x_axis.x,
            self.matrix.y_axis.y,
            self.matrix.z_axis.z,
        )
    }
}

/// 刚体状态（扩展版本，支持完整惯性张量）
#[derive(Debug, Clone, Copy)]
pub struct RigidBodyState {
    /// 位置
    pub position: XYZ<f32>,

    /// 旋转（四元数）
    pub rotation: Quat<f32>,

    /// 线速度
    pub linear_velocity: XYZ<f32>,

    /// 角速度
    pub angular_velocity: XYZ<f32>,

    /// 逆质量（0.0 = 静态物体）
    pub inv_mass: f32,

    /// 局部空间的逆惯性张量
    pub inv_inertia_local: InertiaTensor,

    /// 世界空间的逆惯性张量（缓存）
    pub inv_inertia_world: InertiaTensor,
}

impl RigidBodyState {
    /// 创建新的刚体状态
    pub fn new(
        position: XYZ<f32>,
        rotation: Quat<f32>,
        linear_velocity: XYZ<f32>,
        angular_velocity: XYZ<f32>,
        inv_mass: f32,
        inv_inertia_local: InertiaTensor,
    ) -> Self {
        let inv_inertia_world = inv_inertia_local.transform(rotation);
        Self {
            position,
            rotation,
            linear_velocity,
            angular_velocity,
            inv_mass,
            inv_inertia_local,
            inv_inertia_world,
        }
    }

    /// 创建静态刚体
    pub fn static_body(position: XYZ<f32>, rotation: Quat<f32>) -> Self {
        Self {
            position,
            rotation,
            linear_velocity: XYZ::ZERO,
            angular_velocity: XYZ::ZERO,
            inv_mass: 0.0,
            inv_inertia_local: InertiaTensor::zero(),
            inv_inertia_world: InertiaTensor::zero(),
        }
    }

    /// 返回该刚体是否作为无限质量的固定边界条件。
    pub fn is_static(&self) -> bool {
        self.inv_mass == 0.0
    }

    /// 返回该刚体是否拥有可参与约束分析的六个刚体自由度。
    pub fn is_dynamic(&self) -> bool {
        self.inv_mass > 0.0
    }

    /// 更新世界空间惯性张量
    pub fn update_inertia_world(&mut self) {
        self.inv_inertia_world = self.inv_inertia_local.transform(self.rotation);
    }

    /// 应用线性冲量
    pub fn apply_linear_impulse(&mut self, impulse: XYZ<f32>) {
        self.linear_velocity = self.linear_velocity + impulse * self.inv_mass;
    }

    /// 应用角冲量
    pub fn apply_angular_impulse(&mut self, impulse: XYZ<f32>) {
        let delta_omega = self.inv_inertia_world.apply_angular_impulse(impulse);
        self.angular_velocity = self.angular_velocity + delta_omega;
    }

    /// 计算点的世界空间速度
    pub fn velocity_at_point(&self, world_point: XYZ<f32>) -> XYZ<f32> {
        let r = world_point - self.position;
        self.linear_velocity + self.angular_velocity.cross(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_inertia_tensor_creation() {
        let inertia = InertiaTensor::from_diagonal(1.0, 2.0, 3.0);
        assert!(inertia.is_diagonal());
        assert_eq!(inertia.diagonal(), XYZ::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_inertia_tensor_inverse() {
        let inertia = InertiaTensor::from_diagonal(1.0, 2.0, 4.0);
        let inv = inertia.inverse();
        assert!(inv.is_diagonal());
        assert_relative_eq!(inv.diagonal().x, 1.0, epsilon = 1e-6);
        assert_relative_eq!(inv.diagonal().y, 0.5, epsilon = 1e-6);
        assert_relative_eq!(inv.diagonal().z, 0.25, epsilon = 1e-6);
    }

    #[test]
    fn test_angular_momentum() {
        let inertia = InertiaTensor::from_diagonal(1.0, 2.0, 3.0);
        let omega = XYZ::new(1.0, 1.0, 1.0);
        let l = inertia.angular_momentum(omega);
        assert_eq!(l, XYZ::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_box_inertia() {
        let inertia = InertiaTensor::box_inertia(1.0, 2.0, 2.0, 2.0);
        assert!(inertia.is_diagonal());
        let diag = inertia.diagonal();
        assert_relative_eq!(diag.x, 8.0 / 12.0, epsilon = 1e-6);
        assert_relative_eq!(diag.y, 8.0 / 12.0, epsilon = 1e-6);
        assert_relative_eq!(diag.z, 8.0 / 12.0, epsilon = 1e-6);
    }

    #[test]
    fn test_sphere_inertia() {
        let inertia = InertiaTensor::sphere_inertia(1.0, 1.0);
        assert!(inertia.is_diagonal());
        let diag = inertia.diagonal();
        assert_relative_eq!(diag.x, 0.4, epsilon = 1e-6);
        assert_relative_eq!(diag.y, 0.4, epsilon = 1e-6);
        assert_relative_eq!(diag.z, 0.4, epsilon = 1e-6);
    }

    #[test]
    fn test_cylinder_inertia() {
        let inertia = InertiaTensor::cylinder_inertia(1.0, 1.0, 2.0);
        assert!(inertia.is_diagonal());
        let diag = inertia.diagonal();
        assert_relative_eq!(diag.x, 7.0 / 12.0, epsilon = 1e-6);
        assert_relative_eq!(diag.y, 0.5, epsilon = 1e-6);
        assert_relative_eq!(diag.z, 7.0 / 12.0, epsilon = 1e-6);
    }

    #[test]
    fn test_rigid_body_state_creation() {
        let inertia = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);
        let body = RigidBodyState::new(
            XYZ::ZERO,
            Quat::IDENTITY,
            XYZ::ZERO,
            XYZ::ZERO,
            1.0,
            inertia,
        );
        assert_eq!(body.inv_mass, 1.0);
    }

    #[test]
    fn test_static_body() {
        let body = RigidBodyState::static_body(XYZ::ZERO, Quat::IDENTITY);
        assert_eq!(body.inv_mass, 0.0);
        assert_eq!(body.linear_velocity, XYZ::ZERO);
    }

    #[test]
    fn test_apply_linear_impulse() {
        let inertia = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);
        let mut body = RigidBodyState::new(
            XYZ::ZERO,
            Quat::IDENTITY,
            XYZ::ZERO,
            XYZ::ZERO,
            1.0,
            inertia,
        );

        body.apply_linear_impulse(XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(body.linear_velocity, XYZ::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_apply_angular_impulse() {
        let inertia = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);
        let mut body = RigidBodyState::new(
            XYZ::ZERO,
            Quat::IDENTITY,
            XYZ::ZERO,
            XYZ::ZERO,
            1.0,
            inertia,
        );

        body.apply_angular_impulse(XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(body.angular_velocity, XYZ::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_velocity_at_point() {
        let inertia = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);
        let body = RigidBodyState::new(
            XYZ::ZERO,
            Quat::IDENTITY,
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            1.0,
            inertia,
        );

        let point = XYZ::new(0.0, 0.0, 1.0);
        let vel = body.velocity_at_point(point);
        // v = v_linear + ω × r
        // ω × r = (0, 1, 0) × (0, 0, 1) = (1, 0, 0)
        // v = (1, 0, 0) + (1, 0, 0) = (2, 0, 0)
        assert_relative_eq!(vel.x, 2.0, epsilon = 1e-6);
        assert_relative_eq!(vel.y, 0.0, epsilon = 1e-6);
        assert_relative_eq!(vel.z, 0.0, epsilon = 1e-6);
    }

    #[test]
    fn test_zero_inertia_tensor() {
        // 边界条件：零惯性张量（静态物体）
        let inertia = InertiaTensor::zero();
        assert_eq!(inertia.matrix, Mat3::ZERO);
    }

    #[test]
    fn test_identity_inertia_tensor() {
        // 边界条件：单位惯性张量
        let inertia = InertiaTensor::identity();
        assert_eq!(inertia.matrix, Mat3::IDENTITY);
        assert!(inertia.is_diagonal());
    }

    #[test]
    fn test_inertia_transform_identity_rotation() {
        // 边界条件：单位旋转变换
        let inertia = InertiaTensor::from_diagonal(1.0, 2.0, 3.0);
        let transformed = inertia.transform(Quat::IDENTITY);
        assert_relative_eq!(transformed.diagonal().x, 1.0, epsilon = 1e-6);
        assert_relative_eq!(transformed.diagonal().y, 2.0, epsilon = 1e-6);
        assert_relative_eq!(transformed.diagonal().z, 3.0, epsilon = 1e-6);
    }

    #[test]
    fn test_very_small_inertia() {
        // 数值稳定性：极小惯性
        let inertia = InertiaTensor::from_diagonal(1e-6, 1e-6, 1e-6);
        let inv = inertia.inverse();
        assert!(inv.diagonal().x > 1e5);
    }

    #[test]
    fn test_very_large_inertia() {
        // 数值稳定性：极大惯性
        let inertia = InertiaTensor::from_diagonal(1e6, 1e6, 1e6);
        let inv = inertia.inverse();
        assert!(inv.diagonal().x < 1e-5);
    }

    #[test]
    fn test_anisotropic_inertia() {
        // 各向异性惯性张量
        let inertia = InertiaTensor::from_diagonal(1.0, 10.0, 100.0);
        let omega = XYZ::new(1.0, 1.0, 1.0);
        let l = inertia.angular_momentum(omega);
        assert_relative_eq!(l.x, 1.0, epsilon = 1e-6);
        assert_relative_eq!(l.y, 10.0, epsilon = 1e-6);
        assert_relative_eq!(l.z, 100.0, epsilon = 1e-6);
    }

    #[test]
    fn test_zero_mass_body() {
        // 边界条件：零质量（无限质量，静态物体）
        let body = RigidBodyState::static_body(XYZ::ZERO, Quat::IDENTITY);
        assert_eq!(body.inv_mass, 0.0);

        // 应用冲量不应改变速度
        let mut body_mut = body;
        body_mut.apply_linear_impulse(XYZ::new(100.0, 0.0, 0.0));
        assert_eq!(body_mut.linear_velocity, XYZ::ZERO);
    }

    #[test]
    fn test_apply_impulse_at_center() {
        // 在质心处应用冲量
        let inertia = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);
        let body = RigidBodyState::new(
            XYZ::ZERO,
            Quat::IDENTITY,
            XYZ::ZERO,
            XYZ::ZERO,
            1.0,
            inertia,
        );

        let vel = body.velocity_at_point(XYZ::ZERO);
        assert_eq!(vel, XYZ::ZERO);
    }

    #[test]
    fn test_box_inertia_zero_dimensions() {
        // 退化几何：零尺寸盒子
        let inertia = InertiaTensor::box_inertia(1.0, 0.0, 0.0, 0.0);
        assert_eq!(inertia.diagonal(), XYZ::ZERO);
    }

    #[test]
    fn test_sphere_inertia_zero_radius() {
        // 退化几何：零半径球体
        let inertia = InertiaTensor::sphere_inertia(1.0, 0.0);
        assert_eq!(inertia.diagonal(), XYZ::ZERO);
    }

    #[test]
    fn test_cylinder_inertia_zero_dimensions() {
        // 退化几何：零尺寸圆柱
        let inertia = InertiaTensor::cylinder_inertia(1.0, 0.0, 0.0);
        assert_eq!(inertia.diagonal(), XYZ::ZERO);
    }

    #[test]
    fn test_angular_velocity_zero_momentum() {
        // 边界条件：零角动量
        let inertia = InertiaTensor::from_diagonal(1.0, 2.0, 3.0);
        let omega = inertia.angular_velocity(XYZ::ZERO);
        assert_eq!(omega, XYZ::ZERO);
    }

    #[test]
    fn test_update_inertia_world() {
        // 测试世界空间惯性张量更新
        let inertia = InertiaTensor::from_diagonal(1.0, 2.0, 3.0);
        let mut body = RigidBodyState::new(
            XYZ::ZERO,
            Quat::IDENTITY,
            XYZ::ZERO,
            XYZ::ZERO,
            1.0,
            inertia,
        );

        body.rotation = Quat::from_axis_angle(XYZ::new(0.0, 1.0, 0.0), std::f32::consts::FRAC_PI_2);
        body.update_inertia_world();

        // 旋转后惯性张量应该改变
        assert!(body.inv_inertia_world.matrix != inertia.matrix);
    }
}
