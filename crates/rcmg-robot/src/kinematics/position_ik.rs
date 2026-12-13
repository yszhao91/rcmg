//! 位置IK的DH领域适配；导数和求解迭代分别只由Calculus/Optim拥有。
use super::KinematicChain;
use alloc::{vec, vec::Vec};
use rcmg_calculus::{FiniteDifferenceError, FiniteDifferenceOptions, finite_difference_jacobian};
use rcmg_core::XYZ;
use rcmg_optim::least_squares::{LeastSquaresConfig, LeastSquaresMethod, try_solve_least_squares};

impl KinematicChain {
    /// 求解DH链的末端位置逆运动学，不约束姿态，不自动修改初值或声称全局可达性。
    ///
    /// 直接复用Optim自适应Levenberg–Marquardt和Calculus中心差分。
    /// 修正旧入口实际为固定步长Jᵀe却标作DLS的问题；`damping`现在为LM初始阻尼强度，
    /// 后续调整/缩放遵守Optim合同，并非每轮固定λ²I。没有第二份Robot求解循环。
    ///
    /// `target_pos`和`tolerance`为m；初值长度必须等于自由度，旋转rad、棱柱位移m。
    /// 最大迭代次数是明确预算；零预算、非法输入、数值失败或未达位置容差均返回None。
    /// None不证明目标不可达；一阶方法可在奇异初值停滞，调用方可显式提供其它初值。
    ///
    /// ```
    /// use rcmg_core::XYZ;
    /// use rcmg_robot::kinematics::{Joint,JointType,KinematicChain};
    /// let mut arm=KinematicChain::new();
    /// for length in [1.,1.] {arm.add_joint(Joint::from_dh(JointType::Revolute,length,0.,0.,0.));}
    /// let target=XYZ::new(1.5,0.5,0.);
    /// let q=arm.inverse_kinematics(&target,&[0.2,0.4],200,1e-6,0.01).expect("reachable target");
    /// assert!((arm.end_effector_position(&q)-target).length()<1e-6);
    /// ```
    pub fn inverse_kinematics(
        &self,
        target_pos: &XYZ<f64>,
        q_init: &[f64],
        max_iterations: usize,
        tolerance: f64,
        damping: f64,
    ) -> Option<Vec<f64>> {
        if q_init.len() != self.dof()
            || q_init.iter().any(|v| !v.is_finite())
            || !finite(*target_pos)
            || max_iterations == 0
            || !tolerance.is_finite()
            || tolerance <= 0.
            || !damping.is_finite()
            || damping < 0.
        {
            return None;
        }
        let residual = |q: &[f64]| {
            let value = self.end_effector_position(q) - *target_pos;
            if !finite(value) {
                return Err(FiniteDifferenceError::NonFiniteOutput);
            }
            Ok(vec![value.x, value.y, value.z])
        };
        // 固定链没有优化变量，直接验证原FK；不让空优化问题伪装成功。
        if q_init.is_empty() {
            return ((self.end_effector_position(q_init) - *target_pos).length() < tolerance)
                .then(Vec::new);
        }
        let config = LeastSquaresConfig {
            method: LeastSquaresMethod::LevenbergMarquardt,
            max_iterations,
            residual_tolerance: tolerance,
            initial_damping: damping,
            ..Default::default()
        };
        let options = FiniteDifferenceOptions {
            absolute_step: 1e-6,
            relative_step: 1e-6,
            ..Default::default()
        };
        let result = try_solve_least_squares(q_init, &config, residual, |q| {
            finite_difference_jacobian(
                q,
                |q| {
                    let value = self.end_effector_position(q) - *target_pos;
                    vec![value.x, value.y, value.z]
                },
                options,
            )
            .map(|report| report.jacobian)
        })
        .ok()?;
        // Optim梯度/步长驻点不是IK位置成功证书；必须独立复核真实末端残差。
        let error = (self.end_effector_position(&result.parameters) - *target_pos).length();
        (result.parameters.iter().all(|q| q.is_finite()) && error.is_finite() && error < tolerance)
            .then_some(result.parameters)
    }

    /// 使用100次迭代、1e-3m位置容差和0.01初始阻尼；其它资格同完整入口。
    pub fn inverse_kinematics_simple(
        &self,
        target_pos: &XYZ<f64>,
        q_init: &[f64],
    ) -> Option<Vec<f64>> {
        self.inverse_kinematics(target_pos, q_init, 100, 1e-3, 0.01)
    }
}
fn finite(value: XYZ<f64>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
