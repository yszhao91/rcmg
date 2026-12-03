//! 空间载荷到广义坐标载荷的统一虚功投影。

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use super::{
    ComponentMotionJacobian, MechanismError, MechanismSolver, MechanismSystem, kinematics,
};
use super::spatial_math::{add, cross, subtract};

/// 世界坐标系中的空间扳手。
///
/// `torque` 是作用点处的自由力矩，投影时会自动叠加力臂产生的力矩。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialWrench {
    /// 世界坐标系中的力向量。
    pub force: [f64; 3],
    /// 作用点处的世界坐标系自由力矩。
    pub torque: [f64; 3],
    /// 世界坐标系中的力作用点。
    pub application_point: [f64; 3],
}

/// 一个广义坐标上的力或力矩分量。
#[derive(Debug, Clone, PartialEq)]
pub struct GeneralizedForceTerm {
    /// 广义坐标稳定标识。
    pub coordinate_id: String,
    /// 投影到该坐标的广义力或转矩。
    pub value: f64,
}

/// 空间扳手通过组件运动 Jacobian 投影后的完整结果。
#[derive(Debug, Clone, PartialEq)]
pub struct GeneralizedForceProjection {
    /// 被投影空间扳手所属组件。
    pub component_id: String,
    /// 按机构坐标顺序排列的投影项。
    pub terms: Vec<GeneralizedForceTerm>,
}

/// 按虚功等价关系 `Q = Jv^T F + Jw^T M` 投影空间扳手。
pub fn project_spatial_wrench(
    jacobian: &ComponentMotionJacobian,
    wrench: SpatialWrench,
) -> Result<Vec<f64>, MechanismError> {
    validate(jacobian, wrench)?;
    let dimension = jacobian.linear[0].len();
    let arm = subtract(wrench.application_point, jacobian.pose.translation);
    let moment = add(wrench.torque, cross(arm, wrench.force));
    let mut result = Vec::with_capacity(dimension);
    for coordinate in 0..dimension {
        let value = (0..3).map(|axis| {
            jacobian.linear[axis][coordinate] * wrench.force[axis]
                + jacobian.angular[axis][coordinate] * moment[axis]
        }).sum();
        result.push(value);
    }
    Ok(result)
}

impl MechanismSolver {
    /// 在指定时刻求值机构，并查询一个组件空间扳手的广义力分解。
    pub fn project_component_wrench(
        &self,
        system: &MechanismSystem,
        time: f64,
        component_id: &str,
        wrench: SpatialWrench,
    ) -> Result<GeneralizedForceProjection, MechanismError> {
        let evaluation = self.evaluate(system, time)?;
        let jacobians = kinematics::motion_jacobians(
            &system.component_poses,
            &system.joints,
            &evaluation.coordinates,
            self.tolerance,
        ).map_err(MechanismError::InvalidDefinition)?;
        let jacobian = jacobians.iter().find(|value| value.component_id == component_id)
            .ok_or_else(|| MechanismError::InvalidDefinition(
                format_component_error(component_id),
            ))?;
        let values = project_spatial_wrench(jacobian, wrench)?;
        let terms = system.coordinates.iter().zip(values).map(|(coordinate, value)| {
            GeneralizedForceTerm { coordinate_id: coordinate.id.clone(), value }
        }).collect();
        Ok(GeneralizedForceProjection { component_id: component_id.to_string(), terms })
    }
}

fn validate(
    jacobian: &ComponentMotionJacobian,
    wrench: SpatialWrench,
) -> Result<(), MechanismError> {
    let dimension = jacobian.linear[0].len();
    if jacobian.linear.iter().chain(jacobian.angular.iter())
        .any(|row| row.len() != dimension)
    {
        return Err(MechanismError::InvalidDefinition(
            "组件运动 Jacobian 的列数不一致".to_string(),
        ));
    }
    let finite_wrench = wrench.force.into_iter().chain(wrench.torque)
        .chain(wrench.application_point).all(f64::is_finite);
    let finite_jacobian = jacobian.pose.translation.into_iter().all(f64::is_finite)
        && jacobian.linear.iter().chain(jacobian.angular.iter())
            .flat_map(|row| row.iter()).all(|value| value.is_finite());
    if !finite_wrench || !finite_jacobian {
        return Err(MechanismError::InvalidDefinition(
            "空间扳手或组件运动 Jacobian 包含非有限数值".to_string(),
        ));
    }
    Ok(())
}

fn format_component_error(component_id: &str) -> String {
    alloc::format!("空间载荷引用的组件不存在: {component_id}")
}
