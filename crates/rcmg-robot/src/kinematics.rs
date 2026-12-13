//! 机器人运动学
//!
//! 提供正向运动学（FK）和逆向运动学（IK）计算。

use alloc::vec::Vec;
use rcmg_core::{Mat4, Quat, XYZ, XYZW};

/// 关节类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JointType {
    /// 旋转关节（Revolute）
    Revolute,
    /// 棱柱关节（Prismatic）
    Prismatic,
    /// 固定关节（Fixed）
    Fixed,
}

/// 机器人关节
#[derive(Debug, Clone)]
pub struct Joint {
    /// 关节类型
    pub joint_type: JointType,
    /// 描述用单位轴；本DH链的实际转轴由前序DH坐标框确定，不用此字段覆盖DH。
    pub axis: XYZ<f64>,
    /// 描述用连杆长度（m）；FK实际使用下列DH参数。
    pub length: f64,
    /// DH参数a（m），是FK的实际连杆长度。
    pub dh_a: f64,
    /// DH参数alpha（rad，连杆扭角）。
    pub dh_alpha: f64,
    /// DH参数d（m，连杆偏移）。
    pub dh_d: f64,
    /// DH参数theta（rad，关节角）。
    pub dh_theta: f64,
}

impl Joint {
    /// 创建新关节
    ///
    /// 此入口初始化描述字段，DH仍为零；真实DH链应使用`from_dh`或显式设置DH。
    /// `axis`/`length`不能代替DH参数，不能据此把零DH链当成有长度的机械臂。
    ///
    /// # 参数
    /// - `joint_type`: 关节类型
    /// - `axis`: 关节轴（单位向量）
    /// - `length`: 连杆长度
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_robot::kinematics::{Joint, JointType};
    /// use rcmg_core::XYZ;
    ///
    /// let joint = Joint::new(JointType::Revolute, XYZ::new(0.0, 0.0, 1.0), 1.0);
    /// ```
    pub fn new(joint_type: JointType, axis: XYZ<f64>, length: f64) -> Self {
        Self {
            joint_type,
            axis: axis.normalize(),
            length,
            dh_a: 0.0,
            dh_alpha: 0.0,
            dh_d: 0.0,
            dh_theta: 0.0,
        }
    }

    /// 使用 DH 参数创建关节
    ///
    /// # 参数
    /// - `joint_type`: 关节类型
    /// - `a`: 连杆长度
    /// - `alpha`: 连杆扭角
    /// - `d`: 连杆偏移
    /// - `theta`: 关节角
    pub fn from_dh(joint_type: JointType, a: f64, alpha: f64, d: f64, theta: f64) -> Self {
        Self {
            joint_type,
            axis: XYZ::new(0.0, 0.0, 1.0),
            length: a,
            dh_a: a,
            dh_alpha: alpha,
            dh_d: d,
            dh_theta: theta,
        }
    }

    /// 计算 DH 变换矩阵
    ///
    /// # 参数
    /// - `q`: 关节变量（角度或位移）
    pub fn dh_transform(&self, q: f64) -> Mat4<f64> {
        let (theta, d) = match self.joint_type {
            JointType::Revolute => (self.dh_theta + q, self.dh_d),
            JointType::Prismatic => (self.dh_theta, self.dh_d + q),
            JointType::Fixed => (self.dh_theta, self.dh_d),
        };

        let ct = theta.cos();
        let st = theta.sin();
        let ca = self.dh_alpha.cos();
        let sa = self.dh_alpha.sin();

        // DH 变换矩阵（列主序）
        Mat4::from_cols(
            XYZW::new(ct, st, 0.0, 0.0),
            XYZW::new(-st * ca, ct * ca, sa, 0.0),
            XYZW::new(st * sa, -ct * sa, ca, 0.0),
            XYZW::new(self.dh_a * ct, self.dh_a * st, d, 1.0),
        )
    }
}

/// 运动学链
#[derive(Debug, Clone)]
pub struct KinematicChain {
    /// 关节列表
    joints: Vec<Joint>,
}

impl KinematicChain {
    /// 创建空运动学链
    pub fn new() -> Self {
        Self { joints: Vec::new() }
    }

    /// 添加关节
    pub fn add_joint(&mut self, joint: Joint) {
        self.joints.push(joint);
    }

    /// 获取自由度数量
    pub fn dof(&self) -> usize {
        self.joints
            .iter()
            .filter(|j| j.joint_type != JointType::Fixed)
            .count()
    }

    /// 正向运动学（FK）
    ///
    /// 计算末端执行器的位姿。
    ///
    /// # 参数
    /// - `q`: 关节变量（角度或位移）
    ///
    /// # 返回
    /// 末端执行器的变换矩阵
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_robot::kinematics::{Joint, JointType, KinematicChain};
    /// use rcmg_core::XYZ;
    ///
    /// let mut chain = KinematicChain::new();
    /// chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));
    /// chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));
    ///
    /// let angles = vec![0.5, 0.3];
    /// let transform = chain.forward_kinematics(&angles);
    /// ```
    pub fn forward_kinematics(&self, q: &[f64]) -> Mat4<f64> {
        let mut transform = Mat4::IDENTITY;
        let mut q_idx = 0;

        for joint in &self.joints {
            let joint_q = if joint.joint_type == JointType::Fixed {
                0.0
            } else {
                let val = q[q_idx];
                q_idx += 1;
                val
            };

            transform = transform * joint.dh_transform(joint_q);
        }

        transform
    }

    /// 获取末端执行器位置
    pub fn end_effector_position(&self, q: &[f64]) -> XYZ<f64> {
        let transform = self.forward_kinematics(q);
        XYZ::new(transform.w_axis.x, transform.w_axis.y, transform.w_axis.z)
    }

    /// 获取末端执行器姿态（四元数）
    pub fn end_effector_orientation(&self, q: &[f64]) -> Quat<f64> {
        let transform = self.forward_kinematics(q);
        // 从旋转矩阵提取四元数（Shepperd 方法）
        let trace = transform.x_axis.x + transform.y_axis.y + transform.z_axis.z;

        if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            Quat::from_xyzw(
                (transform.z_axis.y - transform.y_axis.z) / s,
                (transform.x_axis.z - transform.z_axis.x) / s,
                (transform.y_axis.x - transform.x_axis.y) / s,
                0.25 * s,
            )
        } else if transform.x_axis.x > transform.y_axis.y && transform.x_axis.x > transform.z_axis.z
        {
            let s =
                (1.0 + transform.x_axis.x - transform.y_axis.y - transform.z_axis.z).sqrt() * 2.0;
            Quat::from_xyzw(
                0.25 * s,
                (transform.x_axis.y + transform.y_axis.x) / s,
                (transform.x_axis.z + transform.z_axis.x) / s,
                (transform.z_axis.y - transform.y_axis.z) / s,
            )
        } else if transform.y_axis.y > transform.z_axis.z {
            let s =
                (1.0 + transform.y_axis.y - transform.x_axis.x - transform.z_axis.z).sqrt() * 2.0;
            Quat::from_xyzw(
                (transform.x_axis.y + transform.y_axis.x) / s,
                0.25 * s,
                (transform.y_axis.z + transform.z_axis.y) / s,
                (transform.x_axis.z - transform.z_axis.x) / s,
            )
        } else {
            let s =
                (1.0 + transform.z_axis.z - transform.x_axis.x - transform.y_axis.y).sqrt() * 2.0;
            Quat::from_xyzw(
                (transform.x_axis.z + transform.z_axis.x) / s,
                (transform.y_axis.z + transform.z_axis.y) / s,
                0.25 * s,
                (transform.y_axis.x - transform.x_axis.y) / s,
            )
        }
    }
}

impl Default for KinematicChain {
    fn default() -> Self {
        Self::new()
    }
}

mod position_ik;
#[cfg(test)]
mod tests;
