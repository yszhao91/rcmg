//! 多构件节点的显式端点配对规划。

extern crate alloc;
use crate::exact_frame_joint::{
    FrameJointPlan, FrameJointPlanningResult, FrameMemberEnd, FrameMemberEndpoint,
    plan_frame_joints,
};
use alloc::{vec, vec::Vec};

/// 稳定构件端键。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameJointEndpointKey {
    /// 构件索引。
    pub member_index: usize,
    /// 起点或终点。
    pub end: FrameMemberEnd,
}
/// 按输入顺序执行的显式斜接对。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameJointPairing {
    /// 第一个构件端。
    pub first: FrameJointEndpointKey,
    /// 第二个构件端。
    pub second: FrameJointEndpointKey,
}
/// 显式配对错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameJointPairingError {
    /// 容差无效。
    InvalidTolerance,
    /// 构件端不存在。
    EndpointNotFound(usize),
    /// 构件端被重复使用。
    EndpointReused(usize),
    /// 端点不在同一节点。
    EndpointsNotCoincident(usize),
    /// 二构件连接不成立。
    UnsupportedPair(usize),
    /// 显式节点仍有未配对端。
    UnpairedEndpointAtExplicitJoint(usize),
    /// 自动规划失败。
    AutomaticPlanning,
}
/// 先执行显式配对，再自动处理其余端点。
pub fn plan_frame_joint_pairs(
    endpoints: &[FrameMemberEndpoint],
    pairs: &[FrameJointPairing],
    tolerance: f32,
) -> Result<FrameJointPlanningResult, FrameJointPairingError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(FrameJointPairingError::InvalidTolerance);
    }
    let mut used = vec![false; endpoints.len()];
    let mut joints = Vec::<FrameJointPlan>::new();
    for (pair_index, pair) in pairs.iter().enumerate() {
        let first = find(endpoints, pair.first)
            .ok_or(FrameJointPairingError::EndpointNotFound(pair_index))?;
        let second = find(endpoints, pair.second)
            .ok_or(FrameJointPairingError::EndpointNotFound(pair_index))?;
        if used[first] || used[second] || first == second {
            return Err(FrameJointPairingError::EndpointReused(pair_index));
        }
        if (endpoints[first].point - endpoints[second].point).length() > tolerance {
            return Err(FrameJointPairingError::EndpointsNotCoincident(pair_index));
        }
        let planned = plan_frame_joints(&[endpoints[first], endpoints[second]], tolerance)
            .map_err(|_| FrameJointPairingError::UnsupportedPair(pair_index))?;
        if !planned.unsupported.is_empty() || planned.joints.len() != 1 {
            return Err(FrameJointPairingError::UnsupportedPair(pair_index));
        }
        used[first] = true;
        used[second] = true;
        let mut joint = planned
            .joints
            .into_iter()
            .next()
            .ok_or(FrameJointPairingError::UnsupportedPair(pair_index))?;
        joint.joint_index = joints.len();
        joints.push(joint);
    }
    for (index, endpoint) in endpoints
        .iter()
        .enumerate()
        .filter(|(index, _)| !used[*index])
    {
        if endpoints.iter().enumerate().any(|(other, candidate)| {
            used[other] && (candidate.point - endpoint.point).length() <= tolerance
        }) {
            return Err(FrameJointPairingError::UnpairedEndpointAtExplicitJoint(
                index,
            ));
        }
    }
    let remaining_indices = used
        .iter()
        .enumerate()
        .filter_map(|(index, used)| (!*used).then_some(index))
        .collect::<Vec<_>>();
    let remaining = remaining_indices
        .iter()
        .map(|index| endpoints[*index])
        .collect::<Vec<_>>();
    let automatic = plan_frame_joints(&remaining, tolerance)
        .map_err(|_| FrameJointPairingError::AutomaticPlanning)?;
    for mut joint in automatic.joints {
        joint.joint_index = joints.len();
        joints.push(joint);
    }
    let unjoined_endpoints = automatic
        .unjoined_endpoints
        .into_iter()
        .map(|index| remaining_indices[index])
        .collect();
    Ok(FrameJointPlanningResult {
        joints,
        unsupported: automatic.unsupported,
        unjoined_endpoints,
    })
}
fn find(endpoints: &[FrameMemberEndpoint], key: FrameJointEndpointKey) -> Option<usize> {
    endpoints
        .iter()
        .position(|endpoint| endpoint.member_index == key.member_index && endpoint.end == key.end)
}
