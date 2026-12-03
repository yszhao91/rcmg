//! 将框架连接计划应用到已按计划延伸的精确构件实体。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, FaceId};

use crate::exact_brep_plane_split::{ExactBRepPlaneSplitOptions, split_exact_brep_solid_by_plane};
use crate::exact_frame_joint::{FrameJointKind, FrameJointPlan, FrameMemberEnd};

/// 一个已完成中心线延伸和重新扫掠的构件实体。
#[derive(Debug, Clone, Copy)]
pub struct ExactFrameMiterInput<'a> {
    /// 与连接计划一致的构件索引。
    pub member_index: usize,
    /// 当前处理的构件端。
    pub end: FrameMemberEnd,
    /// 必须只包含一个闭合实体的精确拓扑。
    pub topology: &'a BRepTopology,
    /// 当前端实际增加的中心线长度。
    pub available_extension: f32,
}

/// 单个构件斜切后的拓扑演化。
#[derive(Debug, Clone)]
pub struct ExactFrameMiterMemberResult {
    /// 构件索引。
    pub member_index: usize,
    /// 被处理的构件端。
    pub end: FrameMemberEnd,
    /// 裁切并重新封闭后的实体。
    pub topology: BRepTopology,
    /// 原始面到保留后叶子面的映射。
    pub face_map: Vec<(FaceId, FaceId)>,
    /// 斜接平面生成的新封盖面。
    pub cap_faces: Vec<FaceId>,
    /// 平面是否实际切开了输入实体。
    pub changed: bool,
}

/// 一个连接点全部构件的精确裁切结果。
#[derive(Debug, Clone)]
pub struct ExactFrameMiterResult {
    /// 原连接计划序号。
    pub joint_index: usize,
    /// 各构件独立的闭合实体结果。
    pub members: Vec<ExactFrameMiterMemberResult>,
}

/// 框架斜接应用错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactFrameMiterError {
    /// 几何容差无效。
    InvalidTolerance,
    /// 总中心线退让间隙无效。
    InvalidGap,
    /// 连接计划不是可执行的二构件连接。
    InvalidJointPlan,
    /// 缺少计划指定的构件端输入。
    MissingMember(usize),
    /// 同一构件端输入重复。
    DuplicateMember(usize),
    /// 输入没有提供规划要求的延伸余量。
    InsufficientExtension(usize),
    /// 输入不是单一闭合实体或精确平面分裂失败。
    PlaneSplitFailed(usize),
    /// 斜接平面没有实际切入预延伸实体。
    PlaneDidNotCut(usize),
}

/// 对一个连接计划中的每个预延伸构件执行精确半空间裁切。
pub fn apply_frame_joint_miter(
    inputs: &[ExactFrameMiterInput<'_>],
    joint: &FrameJointPlan,
    tolerance: f32,
) -> Result<ExactFrameMiterResult, ExactFrameMiterError> {
    apply_frame_joint_miter_with_gap(inputs, joint, 0.0, tolerance)
}

/// 按总中心线退让间隙对两个构件使用各自偏移后的斜接平面。
pub fn apply_frame_joint_miter_with_gap(
    inputs: &[ExactFrameMiterInput<'_>],
    joint: &FrameJointPlan,
    gap: f32,
    tolerance: f32,
) -> Result<ExactFrameMiterResult, ExactFrameMiterError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactFrameMiterError::InvalidTolerance);
    }
    if !gap.is_finite() || gap < 0.0 {
        return Err(ExactFrameMiterError::InvalidGap);
    }
    if joint.members.len() != 2 || joint.trim_plane_normal.length() <= tolerance {
        return Err(ExactFrameMiterError::InvalidJointPlan);
    }
    let mut results = Vec::with_capacity(2);
    for plan in &joint.members {
        let matching = inputs
            .iter()
            .filter(|input| input.member_index == plan.member_index && input.end == plan.end)
            .collect::<Vec<_>>();
        if matching.is_empty() {
            return Err(ExactFrameMiterError::MissingMember(plan.member_index));
        }
        if matching.len() != 1 {
            return Err(ExactFrameMiterError::DuplicateMember(plan.member_index));
        }
        let input = matching[0];
        if !input.available_extension.is_finite()
            || input.available_extension + tolerance < plan.extension_length
        {
            return Err(ExactFrameMiterError::InsufficientExtension(
                plan.member_index,
            ));
        }
        let options = ExactBRepPlaneSplitOptions {
            keep_positive: plan.keep_positive,
            geometric_tolerance: tolerance,
            ..ExactBRepPlaneSplitOptions::default()
        };
        let plane_origin = joint.point - plan.extension_direction * (gap * 0.5);
        let split = split_exact_brep_solid_by_plane(
            input.topology,
            plane_origin,
            joint.trim_plane_normal,
            options,
        )
        .map_err(|_| ExactFrameMiterError::PlaneSplitFailed(plan.member_index))?;
        if joint.kind == FrameJointKind::Miter && !split.changed {
            return Err(ExactFrameMiterError::PlaneDidNotCut(plan.member_index));
        }
        results.push(ExactFrameMiterMemberResult {
            member_index: plan.member_index,
            end: plan.end,
            topology: split.topology,
            face_map: split.face_map,
            cap_faces: split.cap_faces,
            changed: split.changed,
        });
    }
    Ok(ExactFrameMiterResult {
        joint_index: joint.joint_index,
        members: results,
    })
}
