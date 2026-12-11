//! 可微关节图位姿传播与闭环残差。

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use rcmg_traits::DifferentiableScalar;

use super::super::{ComponentPose, Joint, JointKind};
use super::scalar_pose::{self, ScalarPose};

pub(super) struct ScalarKinematicResult<S> {
    pub poses: Vec<(String, ScalarPose<S>)>,
    pub closures: Vec<(String, [S; 6])>,
    pub diagnostics: Vec<String>,
}

pub(super) fn solve<S: DifferentiableScalar>(
    components: &[ComponentPose],
    joints: &[Joint],
    positions: &[S],
    indices: &BTreeMap<String, usize>,
    tolerance: f64,
) -> Result<ScalarKinematicResult<S>, String> {
    let mut solved = components
        .iter()
        .filter(|component| component.fixed)
        .map(|component| {
            (
                component.component_id.clone(),
                ScalarPose::from_rigid(component.pose),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut diagnostics = Vec::new();
    loop {
        let mut changed = false;
        for joint in joints.iter().filter(|joint| joint.enabled) {
            let parent = solved.get(&joint.parent.component_id).cloned();
            let child = solved.get(&joint.child.component_id).cloned();
            let motion = joint_motion(&joint.kind, positions, indices)?;
            let parent_frame = scalar_pose::frame_pose(&joint.parent, tolerance)?;
            let child_frame = scalar_pose::frame_pose(&joint.child, tolerance)?;
            match (parent, child) {
                (Some(parent), None) => {
                    let pose = scalar_pose::compose(
                        &scalar_pose::compose(
                            &scalar_pose::compose(&parent, &parent_frame),
                            &motion,
                        ),
                        &scalar_pose::inverse(&child_frame, tolerance)?,
                    );
                    solved.insert(joint.child.component_id.clone(), pose);
                    changed = true;
                }
                (None, Some(child)) => {
                    let pose = scalar_pose::compose(
                        &scalar_pose::compose(
                            &scalar_pose::compose(&child, &child_frame),
                            &scalar_pose::inverse(&motion, tolerance)?,
                        ),
                        &scalar_pose::inverse(&parent_frame, tolerance)?,
                    );
                    solved.insert(joint.parent.component_id.clone(), pose);
                    changed = true;
                }
                _ => {}
            }
        }
        if changed {
            continue;
        }
        if let Some(component) = components
            .iter()
            .find(|component| !solved.contains_key(&component.component_id))
        {
            solved.insert(
                component.component_id.clone(),
                ScalarPose::from_rigid(component.pose),
            );
            diagnostics.push(format!(
                "机构岛 {} 没有固定组件，已使用当前位姿作为规范基准",
                component.component_id
            ));
            continue;
        }
        break;
    }
    let mut closures = Vec::new();
    for joint in joints.iter().filter(|joint| joint.enabled) {
        let parent = solved
            .get(&joint.parent.component_id)
            .ok_or_else(|| format!("运动副 {} 的父组件没有位姿", joint.id))?;
        let child = solved
            .get(&joint.child.component_id)
            .ok_or_else(|| format!("运动副 {} 的子组件没有位姿", joint.id))?;
        let expected = scalar_pose::compose(
            &scalar_pose::compose(
                &scalar_pose::compose(parent, &scalar_pose::frame_pose(&joint.parent, tolerance)?),
                &joint_motion(&joint.kind, positions, indices)?,
            ),
            &scalar_pose::inverse(
                &scalar_pose::frame_pose(&joint.child, tolerance)?,
                tolerance,
            )?,
        );
        closures.push((
            joint.id.clone(),
            scalar_pose::closure(&expected, child, tolerance)?,
        ));
    }
    let poses = components
        .iter()
        .map(|component| {
            let pose = solved
                .get(&component.component_id)
                .cloned()
                .unwrap_or_else(|| ScalarPose::from_rigid(component.pose));
            (component.component_id.clone(), pose)
        })
        .collect();
    Ok(ScalarKinematicResult {
        poses,
        closures,
        diagnostics,
    })
}

fn joint_motion<S: DifferentiableScalar>(
    kind: &JointKind,
    positions: &[S],
    indices: &BTreeMap<String, usize>,
) -> Result<ScalarPose<S>, String> {
    let value = |id: &str| {
        indices
            .get(id)
            .map(|index| positions[*index].clone())
            .ok_or_else(|| format!("关节引用的广义坐标不存在: {id}"))
    };
    Ok(match kind {
        JointKind::Fixed => ScalarPose::identity(),
        JointKind::Revolute { angle } => scalar_pose::rotation([0.0, 0.0, 1.0], value(angle)?),
        JointKind::Prismatic { displacement } => {
            scalar_pose::translation([S::constant(0.0), S::constant(0.0), value(displacement)?])
        }
        JointKind::Cylindrical {
            angle,
            displacement,
        }
        | JointKind::Helical {
            angle,
            displacement,
        } => scalar_pose::compose(
            &scalar_pose::translation([S::constant(0.0), S::constant(0.0), value(displacement)?]),
            &scalar_pose::rotation([0.0, 0.0, 1.0], value(angle)?),
        ),
        JointKind::Planar { x, y, angle } => scalar_pose::compose(
            &scalar_pose::translation([value(x)?, value(y)?, S::constant(0.0)]),
            &scalar_pose::rotation([0.0, 0.0, 1.0], value(angle)?),
        ),
        JointKind::Spherical { rx, ry, rz } => scalar_pose::compose(
            &scalar_pose::compose(
                &scalar_pose::rotation([1.0, 0.0, 0.0], value(rx)?),
                &scalar_pose::rotation([0.0, 1.0, 0.0], value(ry)?),
            ),
            &scalar_pose::rotation([0.0, 0.0, 1.0], value(rz)?),
        ),
        JointKind::Universal {
            input_angle,
            output_angle,
        } => scalar_pose::compose(
            &scalar_pose::rotation([1.0, 0.0, 0.0], value(input_angle)?),
            &scalar_pose::rotation([0.0, 1.0, 0.0], value(output_angle)?),
        ),
    })
}
