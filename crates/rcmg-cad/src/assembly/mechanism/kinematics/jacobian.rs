//! 可微关节图到组件空间运动 Jacobian 的统一映射。

use alloc::{collections::BTreeMap, string::String, vec, vec::Vec};

use rcmg_calculus::{
    AutoDiffEvaluationError, Dual64, try_evaluate_value_and_jacobian,
};

use super::{graph, super::{ComponentPose, GeneralizedCoordinate, Joint, RigidPose}};

/// 一个组件相对于全部广义坐标的空间运动 Jacobian。
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentMotionJacobian {
    /// 组件稳定标识。
    pub component_id: String,
    /// Jacobian 求值点对应的世界位姿。
    pub pose: RigidPose,
    /// 世界线速度 Jacobian，三行、按行存储。
    pub linear: [Vec<f64>; 3],
    /// 世界角速度 Jacobian，三行、按行存储。
    pub angular: [Vec<f64>; 3],
}

pub(in crate::assembly::mechanism) fn motion_jacobians(
    components: &[ComponentPose],
    joints: &[Joint],
    coordinates: &[GeneralizedCoordinate],
    tolerance: f64,
) -> Result<Vec<ComponentMotionJacobian>, String> {
    let indices = coordinates.iter().enumerate()
        .map(|(index, coordinate)| (coordinate.id.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let positions = coordinates.iter().map(|coordinate| coordinate.position).collect::<Vec<_>>();
    let automatic = try_evaluate_value_and_jacobian(&positions, |variables: &[Dual64]| {
        let result = graph::solve(components, joints, variables, &indices, tolerance)?;
        Ok::<Vec<Dual64>, String>(result.poses.into_iter().flat_map(|(_, pose)| {
            pose.translation.into_iter().chain(pose.rotation)
        }).collect())
    }).map_err(|error| match error {
        AutoDiffEvaluationError::Evaluation(error) => error,
        AutoDiffEvaluationError::AutoDiff(error) => error.to_string(),
    })?;
    let rows = automatic.jacobian.to_dense().map_err(|error| error.to_string())?.to_rows();
    let values = automatic.values.as_slice();
    let coordinate_count = coordinates.len();
    components.iter().enumerate().map(|(component_index, component)| {
        let offset = component_index * 7;
        let pose = RigidPose {
            translation: [values[offset], values[offset + 1], values[offset + 2]],
            rotation: [values[offset + 3], values[offset + 4], values[offset + 5], values[offset + 6]],
        };
        let mut linear: [Vec<f64>; 3] = core::array::from_fn(|_| vec![0.0; coordinate_count]);
        let mut angular: [Vec<f64>; 3] = core::array::from_fn(|_| vec![0.0; coordinate_count]);
        for axis in 0..3 { linear[axis].copy_from_slice(&rows[offset + axis]); }
        let conjugate = [-pose.rotation[0], -pose.rotation[1], -pose.rotation[2], pose.rotation[3]];
        for coordinate in 0..coordinate_count {
            let derivative = [
                rows[offset + 3][coordinate], rows[offset + 4][coordinate],
                rows[offset + 5][coordinate], rows[offset + 6][coordinate],
            ];
            let world_rate = quaternion_mul(derivative, conjugate);
            for axis in 0..3 { angular[axis][coordinate] = 2.0 * world_rate[axis]; }
        }
        Ok(ComponentMotionJacobian {
            component_id: component.component_id.clone(), pose, linear, angular,
        })
    }).collect()
}

fn quaternion_mul(left: [f64; 4], right: [f64; 4]) -> [f64; 4] {
    [
        left[3]*right[0]+left[0]*right[3]+left[1]*right[2]-left[2]*right[1],
        left[3]*right[1]-left[0]*right[2]+left[1]*right[3]+left[2]*right[0],
        left[3]*right[2]+left[0]*right[1]-left[1]*right[0]+left[2]*right[3],
        left[3]*right[3]-left[0]*right[0]-left[1]*right[1]-left[2]*right[2],
    ]
}
