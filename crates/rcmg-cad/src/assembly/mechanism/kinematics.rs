//! 关节图到组件刚体位姿的传播与闭环诊断。

use alloc::{collections::BTreeMap, string::String, vec::Vec};
use rcmg_traits::DifferentiableScalar;

use super::{ComponentPose, GeneralizedCoordinate, Joint};

mod graph;
mod jacobian;
mod scalar_pose;

pub use jacobian::ComponentMotionJacobian;
pub(super) use jacobian::motion_jacobians;

pub(super) struct KinematicResult {
    pub poses: Vec<ComponentPose>,
    pub closures: Vec<(String, [f64; 6])>,
    pub diagnostics: Vec<String>,
}

pub(super) fn solve(
    components: &[ComponentPose],
    joints: &[Joint],
    coordinates: &[GeneralizedCoordinate],
    tolerance: f64,
) -> Result<KinematicResult, String> {
    let indices = coordinates
        .iter()
        .enumerate()
        .map(|(index, coordinate)| (coordinate.id.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let positions = coordinates
        .iter()
        .map(|coordinate| coordinate.position)
        .collect::<Vec<_>>();
    let result = graph::solve(components, joints, &positions, &indices, tolerance)?;
    let poses = result
        .poses
        .into_iter()
        .map(|(component_id, pose)| {
            let fixed = components
                .iter()
                .find(|component| component.component_id == component_id)
                .is_some_and(|component| component.fixed);
            ComponentPose {
                component_id,
                pose: pose.into_rigid(),
                fixed,
            }
        })
        .collect();
    Ok(KinematicResult {
        poses,
        closures: result.closures,
        diagnostics: result.diagnostics,
    })
}

pub(super) fn closure_residuals<S: DifferentiableScalar>(
    components: &[ComponentPose],
    joints: &[Joint],
    positions: &[S],
    indices: &BTreeMap<String, usize>,
    tolerance: f64,
) -> Result<Vec<S>, String> {
    let result = graph::solve(components, joints, positions, indices, tolerance)?;
    Ok(result
        .closures
        .into_iter()
        .flat_map(|(_, closure)| closure)
        .collect())
}
