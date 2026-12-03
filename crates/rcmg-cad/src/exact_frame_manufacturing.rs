//! 直线框架构件的制造切割计划。

extern crate alloc;

use alloc::vec::Vec;
use core::f32::consts::PI;
use rcmg_core::XYZ;

use crate::exact_frame_joint::{FrameJointKind, FrameMemberEnd, FrameMemberEndpoint};
use crate::exact_frame_joint_pairing::{
    FrameJointPairing, FrameJointPairingError, plan_frame_joint_pairs,
};

/// 一根待规划的直线构件中心线。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameManufacturingLine {
    /// 调用方维护的稳定构件索引。
    pub member_index: usize,
    /// 中心线起点。
    pub start: XYZ<f32>,
    /// 中心线终点。
    pub end: XYZ<f32>,
}

/// 构件端的制造切割类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameEndCutKind {
    /// 未连接端的垂直方切。
    Square,
    /// 两根非共线构件的等角斜切。
    Miter,
    /// 两根反向共线构件的平面对接。
    CollinearButt,
}

/// 一个构件端的制造切割数据。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameEndCutPlan {
    /// 构件端类型。
    pub end: FrameMemberEnd,
    /// 切割类型。
    pub kind: FrameEndCutKind,
    /// 相对垂直方切面的锯切斜角。
    pub bevel_angle_radians: f32,
    /// 为连接间隙向构件内部退让的中心线长度。
    pub gap_setback: f32,
    /// 连接计划序号，未连接端为空。
    pub joint_index: Option<usize>,
    /// 连接点，未连接端为空。
    pub joint_point: Option<XYZ<f32>>,
    /// 共享裁切平面法向，未连接端为空。
    pub cut_plane_normal: Option<XYZ<f32>>,
}

/// 一根直线构件的完整制造切割计划。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameMemberCutPlan {
    /// 调用方维护的稳定构件索引。
    pub member_index: usize,
    /// 原始中心线名义长度。
    pub nominal_centerline_length: f32,
    /// 应用两端连接间隙后的成品中心线长度。
    pub finished_centerline_length: f32,
    /// 起点切割数据。
    pub start: FrameEndCutPlan,
    /// 终点切割数据。
    pub end: FrameEndCutPlan,
}

/// 制造切割规划结果。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameManufacturingPlan {
    /// 每根输入构件的切割计划。
    pub members: Vec<FrameMemberCutPlan>,
    /// 成功解析的连接节点数量。
    pub joint_count: usize,
}

/// 制造切割规划失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameManufacturingError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 连接间隙不是有限非负数。
    InvalidGap,
    /// 中心线退化或包含非有限坐标。
    InvalidMember(usize),
    /// 构件索引重复。
    DuplicateMemberIndex(usize),
    /// 端点配对或自动连接规划失败。
    JointPlanning(FrameJointPairingError),
    /// 存在无法自动解析的多构件或重叠节点。
    UnsupportedJointCount(usize),
    /// 间隙使成品中心线长度退化。
    FinishedLengthNonPositive(usize),
}

/// 生成直线构件两端的解析制造切割计划。
pub fn plan_frame_manufacturing_cuts(
    lines: &[FrameManufacturingLine],
    pairings: &[FrameJointPairing],
    gap: f32,
    tolerance: f32,
) -> Result<FrameManufacturingPlan, FrameManufacturingError> {
    validate(lines, gap, tolerance)?;
    let endpoints = lines
        .iter()
        .flat_map(|line| {
            let direction = (line.end - line.start).normalize();
            [
                FrameMemberEndpoint {
                    member_index: line.member_index,
                    end: FrameMemberEnd::Start,
                    point: line.start,
                    direction_from_joint: direction,
                    section_bound_radius: 1.0,
                },
                FrameMemberEndpoint {
                    member_index: line.member_index,
                    end: FrameMemberEnd::End,
                    point: line.end,
                    direction_from_joint: direction * -1.0,
                    section_bound_radius: 1.0,
                },
            ]
        })
        .collect::<Vec<_>>();
    let joints = plan_frame_joint_pairs(&endpoints, pairings, tolerance)
        .map_err(FrameManufacturingError::JointPlanning)?;
    if !joints.unsupported.is_empty() {
        return Err(FrameManufacturingError::UnsupportedJointCount(
            joints.unsupported.len(),
        ));
    }
    let mut members = lines
        .iter()
        .map(|line| {
            let length = (line.end - line.start).length();
            FrameMemberCutPlan {
                member_index: line.member_index,
                nominal_centerline_length: length,
                finished_centerline_length: length,
                start: square(FrameMemberEnd::Start),
                end: square(FrameMemberEnd::End),
            }
        })
        .collect::<Vec<_>>();
    for joint in &joints.joints {
        let kind = match joint.kind {
            FrameJointKind::Miter => FrameEndCutKind::Miter,
            FrameJointKind::CollinearButt => FrameEndCutKind::CollinearButt,
        };
        let bevel = ((PI - joint.included_angle_radians) * 0.5).abs();
        for trim in &joint.members {
            let position = members
                .iter()
                .position(|member| member.member_index == trim.member_index)
                .ok_or(FrameManufacturingError::InvalidMember(trim.member_index))?;
            let plan = FrameEndCutPlan {
                end: trim.end,
                kind,
                bevel_angle_radians: bevel,
                gap_setback: gap * 0.5,
                joint_index: Some(joint.joint_index),
                joint_point: Some(joint.point),
                cut_plane_normal: Some(joint.trim_plane_normal),
            };
            match trim.end {
                FrameMemberEnd::Start => members[position].start = plan,
                FrameMemberEnd::End => members[position].end = plan,
            }
            members[position].finished_centerline_length -= gap * 0.5;
        }
    }
    if let Some(member) = members
        .iter()
        .find(|member| member.finished_centerline_length <= tolerance)
    {
        return Err(FrameManufacturingError::FinishedLengthNonPositive(
            member.member_index,
        ));
    }
    Ok(FrameManufacturingPlan {
        members,
        joint_count: joints.joints.len(),
    })
}

fn square(end: FrameMemberEnd) -> FrameEndCutPlan {
    FrameEndCutPlan {
        end,
        kind: FrameEndCutKind::Square,
        bevel_angle_radians: 0.0,
        gap_setback: 0.0,
        joint_index: None,
        joint_point: None,
        cut_plane_normal: None,
    }
}
fn validate(
    lines: &[FrameManufacturingLine],
    gap: f32,
    tolerance: f32,
) -> Result<(), FrameManufacturingError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(FrameManufacturingError::InvalidTolerance);
    }
    if !gap.is_finite() || gap < 0.0 {
        return Err(FrameManufacturingError::InvalidGap);
    }
    for (position, line) in lines.iter().enumerate() {
        if lines[..position]
            .iter()
            .any(|other| other.member_index == line.member_index)
        {
            return Err(FrameManufacturingError::DuplicateMemberIndex(
                line.member_index,
            ));
        }
        let length = (line.end - line.start).length();
        if !length.is_finite() || length <= tolerance {
            return Err(FrameManufacturingError::InvalidMember(line.member_index));
        }
    }
    Ok(())
}
