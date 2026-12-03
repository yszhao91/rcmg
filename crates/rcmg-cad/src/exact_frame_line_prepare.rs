//! 直线框架构件的端点连接、延伸量聚合与中心线准备。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

use crate::exact_frame_joint::{
    FrameJointPlan, FrameJointPlanningResult, FrameMemberEnd, FrameMemberEndpoint,
    UnsupportedFrameJoint, plan_frame_joints,
};
use crate::exact_frame_joint_pairing::{FrameJointPairing, plan_frame_joint_pairs};

/// 一条原始直线构件中心线。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameLineMember {
    /// 调用方维护的构件索引。
    pub member_index: usize,
    /// 原始路径起点。
    pub start: XYZ<f32>,
    /// 原始路径终点。
    pub end: XYZ<f32>,
    /// 截面相对中心线的包围半径。
    pub section_bound_radius: f32,
}

/// 已按全部连接计划延伸的直线构件。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PreparedFrameLineMember {
    /// 构件索引。
    pub member_index: usize,
    /// 原始路径起点。
    pub original_start: XYZ<f32>,
    /// 原始路径终点。
    pub original_end: XYZ<f32>,
    /// 用于精确扫掠的延伸起点。
    pub extended_start: XYZ<f32>,
    /// 用于精确扫掠的延伸终点。
    pub extended_end: XYZ<f32>,
    /// 起点实际延伸长度。
    pub start_extension: f32,
    /// 终点实际延伸长度。
    pub end_extension: f32,
}

/// 直线构件准备阶段的完整输出。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameLinePreparation {
    /// 按输入顺序排列的已延伸构件。
    pub members: Vec<PreparedFrameLineMember>,
    /// 可执行的二构件连接计划。
    pub joints: Vec<FrameJointPlan>,
    /// 需要显式主构件或优先级的节点。
    pub unsupported: Vec<UnsupportedFrameJoint>,
    /// 未参与任何连接的构件端点输入索引。
    pub unjoined_endpoints: Vec<usize>,
}

/// 直线构件准备错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameLinePreparationError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 构件索引重复。
    DuplicateMember(usize),
    /// 中心线退化或包含非有限坐标。
    InvalidSegment(usize),
    /// 截面包围半径无效。
    InvalidSectionBound(usize),
    /// 底层连接规划失败。
    JointPlanning,
}

/// 从原始直线中心线一次生成连接图和可供扫掠的延伸中心线。
pub fn prepare_frame_line_members(
    members: &[FrameLineMember],
    tolerance: f32,
) -> Result<FrameLinePreparation, FrameLinePreparationError> {
    prepare_frame_line_members_with_pairs(members, &[], tolerance)
}
/// 使用显式端点配对准备多构件节点。
pub fn prepare_frame_line_members_with_pairs(
    members: &[FrameLineMember],
    pairs: &[FrameJointPairing],
    tolerance: f32,
) -> Result<FrameLinePreparation, FrameLinePreparationError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(FrameLinePreparationError::InvalidTolerance);
    }
    let mut endpoints = Vec::with_capacity(members.len() * 2);
    for (index, member) in members.iter().enumerate() {
        if members[..index]
            .iter()
            .any(|other| other.member_index == member.member_index)
        {
            return Err(FrameLinePreparationError::DuplicateMember(
                member.member_index,
            ));
        }
        let delta = member.end - member.start;
        let length = delta.length();
        if !finite(member.start)
            || !finite(member.end)
            || !length.is_finite()
            || length <= tolerance
        {
            return Err(FrameLinePreparationError::InvalidSegment(
                member.member_index,
            ));
        }
        if !member.section_bound_radius.is_finite() || member.section_bound_radius <= 0.0 {
            return Err(FrameLinePreparationError::InvalidSectionBound(
                member.member_index,
            ));
        }
        let direction = delta / length;
        endpoints.push(FrameMemberEndpoint {
            member_index: member.member_index,
            end: FrameMemberEnd::Start,
            point: member.start,
            direction_from_joint: direction,
            section_bound_radius: member.section_bound_radius,
        });
        endpoints.push(FrameMemberEndpoint {
            member_index: member.member_index,
            end: FrameMemberEnd::End,
            point: member.end,
            direction_from_joint: -direction,
            section_bound_radius: member.section_bound_radius,
        });
    }
    let FrameJointPlanningResult {
        joints,
        unsupported,
        unjoined_endpoints,
    } = if pairs.is_empty() {
        plan_frame_joints(&endpoints, tolerance)
            .map_err(|_| FrameLinePreparationError::JointPlanning)?
    } else {
        plan_frame_joint_pairs(&endpoints, pairs, tolerance)
            .map_err(|_| FrameLinePreparationError::JointPlanning)?
    };
    let mut extensions = vec![(0.0f32, 0.0f32); members.len()];
    for joint in &joints {
        for plan in &joint.members {
            let member_position = members
                .iter()
                .position(|member| member.member_index == plan.member_index)
                .ok_or(FrameLinePreparationError::JointPlanning)?;
            let value = match plan.end {
                FrameMemberEnd::Start => &mut extensions[member_position].0,
                FrameMemberEnd::End => &mut extensions[member_position].1,
            };
            *value = value.max(plan.extension_length);
        }
    }
    let prepared = members
        .iter()
        .zip(extensions)
        .map(|(member, extension)| {
            let direction = (member.end - member.start).normalize();
            PreparedFrameLineMember {
                member_index: member.member_index,
                original_start: member.start,
                original_end: member.end,
                extended_start: member.start - direction * extension.0,
                extended_end: member.end + direction * extension.1,
                start_extension: extension.0,
                end_extension: extension.1,
            }
        })
        .collect();
    Ok(FrameLinePreparation {
        members: prepared,
        joints,
        unsupported,
        unjoined_endpoints,
    })
}

fn finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
