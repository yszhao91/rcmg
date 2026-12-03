//! 组件空间运动 Jacobian 的稳定查询接口。

use alloc::vec::Vec;

use super::{
    ComponentMotionJacobian, MechanismError, MechanismSolver, MechanismSystem, kinematics,
};

impl MechanismSolver {
    /// 在完成驱动与约束求值后计算每个组件的空间运动 Jacobian。
    pub fn component_motion_jacobians(
        &self,
        system: &MechanismSystem,
        time: f64,
    ) -> Result<Vec<ComponentMotionJacobian>, MechanismError> {
        let evaluation = self.evaluate(system, time)?;
        kinematics::motion_jacobians(
            &system.component_poses,
            &system.joints,
            &evaluation.coordinates,
            self.tolerance,
        ).map_err(MechanismError::InvalidDefinition)
    }
}
