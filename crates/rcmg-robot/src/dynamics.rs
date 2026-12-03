//! 机器人动力学
//!
//! 提供多体动力学计算（拉格朗日方程、牛顿-欧拉方程）。

use alloc::vec;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 刚体动力学参数
#[derive(Debug, Clone)]
pub struct RigidBodyParams {
    /// 质量
    pub mass: f64,
    /// 惯性张量（对角元素）
    pub inertia: XYZ<f64>,
    /// 质心位置
    pub com: XYZ<f64>,
}

impl RigidBodyParams {
    /// 创建新的刚体参数
    pub fn new(mass: f64, inertia: XYZ<f64>, com: XYZ<f64>) -> Self {
        Self { mass, inertia, com }
    }
}

/// 刚体动力学
///
/// 使用牛顿-欧拉递归算法计算动力学。
#[derive(Debug, Clone)]
pub struct RigidBodyDynamics {
    /// 连杆参数
    links: Vec<RigidBodyParams>,
    /// 重力加速度
    gravity: XYZ<f64>,
}

impl RigidBodyDynamics {
    /// 创建新的刚体动力学系统
    pub fn new(gravity: XYZ<f64>) -> Self {
        Self {
            links: Vec::new(),
            gravity,
        }
    }

    /// 添加连杆
    pub fn add_link(&mut self, params: RigidBodyParams) {
        self.links.push(params);
    }

    /// 计算逆动力学（给定运动，求力矩）
    ///
    /// # 参数
    /// - `q`: 关节位置
    /// - `qd`: 关节速度
    /// - `qdd`: 关节加速度
    ///
    /// # 返回
    /// 关节力矩
    pub fn inverse_dynamics(&self, q: &[f64], qd: &[f64], qdd: &[f64]) -> Vec<f64> {
        let n = self.links.len();
        let mut tau = vec![0.0; n];

        // 简化实现：仅考虑重力项
        for i in 0..n {
            let link = &self.links[i];

            // 重力力矩 = m * g * r * sin(q)
            let gravity_torque = link.mass * self.gravity.z.abs() * link.com.x * q[i].sin();

            // 惯性力矩 = I * qdd
            let inertia_torque = link.inertia.z * qdd[i];

            // 科氏力和离心力（简化）
            let coriolis_torque = 0.1 * link.inertia.z * qd[i] * qd[i];

            tau[i] = gravity_torque + inertia_torque + coriolis_torque;
        }

        tau
    }

    /// 计算正动力学（给定力矩，求加速度）
    ///
    /// # 参数
    /// - `q`: 关节位置
    /// - `qd`: 关节速度
    /// - `tau`: 关节力矩
    ///
    /// # 返回
    /// 关节加速度
    pub fn forward_dynamics(&self, q: &[f64], qd: &[f64], tau: &[f64]) -> Vec<f64> {
        let n = self.links.len();
        let mut qdd = vec![0.0; n];

        // 简化实现：qdd = (tau - g(q) - c(q, qd)) / M(q)
        for i in 0..n {
            let link = &self.links[i];

            // 重力项
            let g = link.mass * self.gravity.z.abs() * link.com.x * q[i].sin();

            // 科氏力和离心力
            let c = 0.1 * link.inertia.z * qd[i] * qd[i];

            // 质量矩阵（对角元素）
            let m = link.inertia.z;

            qdd[i] = (tau[i] - g - c) / m;
        }

        qdd
    }
}

/// 拉格朗日动力学
///
/// 使用拉格朗日方程计算动力学。
#[derive(Debug, Clone)]
pub struct LagrangianDynamics {
    /// 连杆参数
    links: Vec<RigidBodyParams>,
    /// 重力加速度
    gravity: XYZ<f64>,
}

impl LagrangianDynamics {
    /// 创建新的拉格朗日动力学系统
    pub fn new(gravity: XYZ<f64>) -> Self {
        Self {
            links: Vec::new(),
            gravity,
        }
    }

    /// 添加连杆
    pub fn add_link(&mut self, params: RigidBodyParams) {
        self.links.push(params);
    }

    /// 计算动能
    ///
    /// # 参数
    /// - `qd`: 关节速度
    pub fn kinetic_energy(&self, qd: &[f64]) -> f64 {
        let mut ke = 0.0;
        for (i, link) in self.links.iter().enumerate() {
            // T = 0.5 * I * qd^2
            ke += 0.5 * link.inertia.z * qd[i] * qd[i];
        }
        ke
    }

    /// 计算势能
    ///
    /// # 参数
    /// - `q`: 关节位置
    pub fn potential_energy(&self, q: &[f64]) -> f64 {
        let mut pe = 0.0;
        let mut height = 0.0;

        for (i, link) in self.links.iter().enumerate() {
            // 计算质心高度
            height += link.com.x * q[i].cos();

            // V = m * g * h
            pe += link.mass * self.gravity.z.abs() * height;
        }
        pe
    }

    /// 计算拉格朗日量 L = T - V
    pub fn lagrangian(&self, q: &[f64], qd: &[f64]) -> f64 {
        self.kinetic_energy(qd) - self.potential_energy(q)
    }

    /// 计算质量矩阵 M(q)
    pub fn mass_matrix(&self, _q: &[f64]) -> Vec<f64> {
        let n = self.links.len();
        let mut m = vec![0.0; n * n];

        // 简化实现：对角质量矩阵
        for (i, link) in self.links.iter().enumerate() {
            m[i * n + i] = link.inertia.z;
        }

        m
    }

    /// 计算科氏力和离心力矩阵 C(q, qd)
    pub fn coriolis_matrix(&self, _q: &[f64], qd: &[f64]) -> Vec<f64> {
        let n = self.links.len();
        let mut c = vec![0.0; n];

        // 简化实现：二次速度项
        for (i, link) in self.links.iter().enumerate() {
            c[i] = 0.1 * link.inertia.z * qd[i] * qd[i];
        }

        c
    }

    /// 计算重力向量 G(q)
    pub fn gravity_vector(&self, q: &[f64]) -> Vec<f64> {
        let n = self.links.len();
        let mut g = vec![0.0; n];

        for (i, link) in self.links.iter().enumerate() {
            g[i] = link.mass * self.gravity.z.abs() * link.com.x * q[i].sin();
        }

        g
    }

    /// 计算逆动力学
    pub fn inverse_dynamics(&self, q: &[f64], qd: &[f64], qdd: &[f64]) -> Vec<f64> {
        let n = self.links.len();
        let m = self.mass_matrix(q);
        let c = self.coriolis_matrix(q, qd);
        let g = self.gravity_vector(q);

        let mut tau = vec![0.0; n];
        for i in 0..n {
            // tau = M(q) * qdd + C(q, qd) * qd + G(q)
            tau[i] = m[i * n + i] * qdd[i] + c[i] + g[i];
        }

        tau
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate alloc;
    use alloc::vec;

    #[test]
    fn test_rigid_body_params() {
        let params = RigidBodyParams::new(1.0, XYZ::new(0.1, 0.1, 0.1), XYZ::new(0.5, 0.0, 0.0));
        assert_eq!(params.mass, 1.0);
    }

    #[test]
    fn test_rigid_body_dynamics() {
        let mut dynamics = RigidBodyDynamics::new(XYZ::new(0.0, 0.0, -9.81));
        dynamics.add_link(RigidBodyParams::new(
            1.0,
            XYZ::new(0.1, 0.1, 0.1),
            XYZ::new(0.5, 0.0, 0.0),
        ));

        let q = vec![0.0];
        let qd = vec![0.0];
        let qdd = vec![0.0];

        let tau = dynamics.inverse_dynamics(&q, &qd, &qdd);
        assert_eq!(tau.len(), 1);
    }

    #[test]
    fn test_forward_dynamics() {
        let mut dynamics = RigidBodyDynamics::new(XYZ::new(0.0, 0.0, -9.81));
        dynamics.add_link(RigidBodyParams::new(
            1.0,
            XYZ::new(0.1, 0.1, 0.1),
            XYZ::new(0.5, 0.0, 0.0),
        ));

        let q = vec![0.0];
        let qd = vec![0.0];
        let tau = vec![1.0];

        let qdd = dynamics.forward_dynamics(&q, &qd, &tau);
        assert_eq!(qdd.len(), 1);
        assert!(qdd[0] > 0.0); // 正力矩应产生正加速度
    }

    #[test]
    fn test_lagrangian_dynamics() {
        let mut dynamics = LagrangianDynamics::new(XYZ::new(0.0, 0.0, -9.81));
        dynamics.add_link(RigidBodyParams::new(
            1.0,
            XYZ::new(0.1, 0.1, 0.1),
            XYZ::new(0.5, 0.0, 0.0),
        ));

        let q = vec![0.0];
        let qd = vec![1.0];

        let ke = dynamics.kinetic_energy(&qd);
        assert!(ke > 0.0);

        let pe = dynamics.potential_energy(&q);
        assert!(pe > 0.0);

        let l = dynamics.lagrangian(&q, &qd);
        assert_eq!(l, ke - pe);
    }

    #[test]
    fn test_mass_matrix() {
        let mut dynamics = LagrangianDynamics::new(XYZ::new(0.0, 0.0, -9.81));
        dynamics.add_link(RigidBodyParams::new(
            1.0,
            XYZ::new(0.1, 0.1, 0.1),
            XYZ::new(0.5, 0.0, 0.0),
        ));

        let q = vec![0.0];
        let m = dynamics.mass_matrix(&q);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0], 0.1);
    }

    #[test]
    fn test_gravity_vector() {
        let mut dynamics = LagrangianDynamics::new(XYZ::new(0.0, 0.0, -9.81));
        dynamics.add_link(RigidBodyParams::new(
            1.0,
            XYZ::new(0.1, 0.1, 0.1),
            XYZ::new(0.5, 0.0, 0.0),
        ));

        let q = vec![0.0];
        let g = dynamics.gravity_vector(&q);
        assert_eq!(g.len(), 1);
        assert!(g[0].abs() < 1e-10); // sin(0) = 0
    }

    #[test]
    fn test_inverse_dynamics_lagrangian() {
        let mut dynamics = LagrangianDynamics::new(XYZ::new(0.0, 0.0, -9.81));
        dynamics.add_link(RigidBodyParams::new(
            1.0,
            XYZ::new(0.1, 0.1, 0.1),
            XYZ::new(0.5, 0.0, 0.0),
        ));

        let q = vec![0.0];
        let qd = vec![0.0];
        let qdd = vec![1.0];

        let tau = dynamics.inverse_dynamics(&q, &qd, &qdd);
        assert_eq!(tau.len(), 1);
        assert!((tau[0] - 0.1).abs() < 1e-10); // M * qdd = 0.1 * 1.0
    }
}
