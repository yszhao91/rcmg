//! 框架构件端点连接图与斜接裁切计划。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

/// 构件参与连接的是起点还是终点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameMemberEnd {
    /// 路径起点。
    Start,
    /// 路径终点。
    End,
}

/// 一个构件端点的几何输入。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameMemberEndpoint {
    /// 调用方维护的构件索引。
    pub member_index: usize,
    /// 构件端类型。
    pub end: FrameMemberEnd,
    /// 中心线路径端点。
    pub point: XYZ<f32>,
    /// 从连接点指向构件内部的切向方向。
    pub direction_from_joint: XYZ<f32>,
    /// 截面相对中心线的最大包围半径。
    pub section_bound_radius: f32,
}

/// 可由解析平面完成的二构件连接类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameJointKind {
    /// 两条非共线构件的等角斜接。
    Miter,
    /// 两条反向共线构件的平面对接。
    CollinearButt,
}

/// 单个构件端的延伸与半空间裁切计划。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameMemberTrimPlan {
    /// 构件索引。
    pub member_index: usize,
    /// 构件端类型。
    pub end: FrameMemberEnd,
    /// 延伸方向，始终从原端点指向连接点外侧。
    pub extension_direction: XYZ<f32>,
    /// 为覆盖斜切截面所需的最小延伸长度。
    pub extension_length: f32,
    /// 是否保留裁切平面的法向正侧。
    pub keep_positive: bool,
}

/// 一个连接点的共享裁切平面和成员计划。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameJointPlan {
    /// 连接图中的确定性序号。
    pub joint_index: usize,
    /// 聚类后的连接点。
    pub point: XYZ<f32>,
    /// 连接类型。
    pub kind: FrameJointKind,
    /// 两构件中心线的夹角。
    pub included_angle_radians: f32,
    /// 共享裁切平面单位法向。
    pub trim_plane_normal: XYZ<f32>,
    /// 两个构件端的计划。
    pub members: Vec<FrameMemberTrimPlan>,
}

/// 无法自动生成二构件斜接的原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnsupportedFrameJointReason {
    /// 三个以上构件汇聚，需要显式主构件或优先级。
    MultiMemberRequiresPriority,
    /// 两构件从连接点沿同一方向重叠。
    OverlappingMembers,
    /// 同一构件的两个端点聚合在同一连接点。
    SelfJoint,
}

/// 一个需要调用方决策的连接点。
#[derive(Debug, Clone, PartialEq)]
pub struct UnsupportedFrameJoint {
    /// 聚类后的连接点。
    pub point: XYZ<f32>,
    /// 涉及的构件索引。
    pub member_indices: Vec<usize>,
    /// 阻止自动处理的原因。
    pub reason: UnsupportedFrameJointReason,
}

/// 整条框架端点连接图的规划结果。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameJointPlanningResult {
    /// 可直接执行的连接计划。
    pub joints: Vec<FrameJointPlan>,
    /// 需要显式连接规则的节点。
    pub unsupported: Vec<UnsupportedFrameJoint>,
    /// 未与其他端点连接的输入索引。
    pub unjoined_endpoints: Vec<usize>,
}

/// 框架连接规划输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameJointPlanningError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 端点、方向或截面包围半径无效。
    InvalidEndpoint(usize),
    /// 同一构件端被重复提供。
    DuplicateEndpoint(usize),
}

/// 建立端点连接图并为可判定的二构件节点生成精确斜接计划。
pub fn plan_frame_joints(
    endpoints: &[FrameMemberEndpoint],
    tolerance: f32,
) -> Result<FrameJointPlanningResult, FrameJointPlanningError> {
    validate(endpoints, tolerance)?;
    let mut assigned = vec![false; endpoints.len()];
    let mut clusters = Vec::new();
    for seed in 0..endpoints.len() {
        if assigned[seed] {
            continue;
        }
        assigned[seed] = true;
        let mut cluster = vec![seed];
        let mut cursor = 0;
        while cursor < cluster.len() {
            let current = cluster[cursor];
            cursor += 1;
            for candidate in 0..endpoints.len() {
                if !assigned[candidate]
                    && (endpoints[current].point - endpoints[candidate].point).length() <= tolerance
                {
                    assigned[candidate] = true;
                    cluster.push(candidate);
                }
            }
        }
        clusters.push(cluster);
    }
    let mut joints = Vec::new();
    let mut unsupported = Vec::new();
    let mut unjoined_endpoints = Vec::new();
    for cluster in clusters {
        if cluster.len() == 1 {
            unjoined_endpoints.push(cluster[0]);
            continue;
        }
        let point = centroid(endpoints, &cluster);
        let members = cluster
            .iter()
            .map(|index| endpoints[*index].member_index)
            .collect::<Vec<_>>();
        let reason = if cluster.iter().enumerate().any(|(offset, first)| {
            cluster
                .iter()
                .skip(offset + 1)
                .any(|second| endpoints[*first].member_index == endpoints[*second].member_index)
        }) {
            Some(UnsupportedFrameJointReason::SelfJoint)
        } else if cluster.len() != 2 {
            Some(UnsupportedFrameJointReason::MultiMemberRequiresPriority)
        } else {
            None
        };
        if let Some(reason) = reason {
            unsupported.push(UnsupportedFrameJoint {
                point,
                member_indices: members,
                reason,
            });
            continue;
        }
        let first = endpoints[cluster[0]];
        let second = endpoints[cluster[1]];
        let first_direction = first.direction_from_joint.normalize();
        let second_direction = second.direction_from_joint.normalize();
        let dot = first_direction.dot(second_direction).clamp(-1.0, 1.0);
        let cross = first_direction.cross(second_direction).length();
        if cross <= tolerance && dot > 0.0 {
            unsupported.push(UnsupportedFrameJoint {
                point,
                member_indices: members,
                reason: UnsupportedFrameJointReason::OverlappingMembers,
            });
            continue;
        }
        let (kind, normal) = if cross <= tolerance {
            (FrameJointKind::CollinearButt, first_direction)
        } else {
            (
                FrameJointKind::Miter,
                (first_direction - second_direction).normalize(),
            )
        };
        let plans = [first, second]
            .into_iter()
            .map(|endpoint| {
                let direction = endpoint.direction_from_joint.normalize();
                let denominator = normal.dot(direction).abs();
                let normal_perpendicular = (normal - direction * normal.dot(direction)).length();
                let extension_length = if kind == FrameJointKind::Miter {
                    endpoint.section_bound_radius * normal_perpendicular
                        / denominator.max(tolerance)
                        + tolerance
                } else {
                    0.0
                };
                FrameMemberTrimPlan {
                    member_index: endpoint.member_index,
                    end: endpoint.end,
                    extension_direction: -direction,
                    extension_length,
                    keep_positive: normal.dot(direction) > 0.0,
                }
            })
            .collect();
        joints.push(FrameJointPlan {
            joint_index: joints.len(),
            point,
            kind,
            included_angle_radians: dot.acos(),
            trim_plane_normal: normal,
            members: plans,
        });
    }
    Ok(FrameJointPlanningResult {
        joints,
        unsupported,
        unjoined_endpoints,
    })
}

fn validate(
    endpoints: &[FrameMemberEndpoint],
    tolerance: f32,
) -> Result<(), FrameJointPlanningError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(FrameJointPlanningError::InvalidTolerance);
    }
    for (index, endpoint) in endpoints.iter().enumerate() {
        if !finite(endpoint.point)
            || !finite(endpoint.direction_from_joint)
            || endpoint.direction_from_joint.length() <= tolerance
            || !endpoint.section_bound_radius.is_finite()
            || endpoint.section_bound_radius <= 0.0
        {
            return Err(FrameJointPlanningError::InvalidEndpoint(index));
        }
        if endpoints[..index]
            .iter()
            .any(|other| other.member_index == endpoint.member_index && other.end == endpoint.end)
        {
            return Err(FrameJointPlanningError::DuplicateEndpoint(index));
        }
    }
    Ok(())
}

fn centroid(endpoints: &[FrameMemberEndpoint], cluster: &[usize]) -> XYZ<f32> {
    cluster.iter().fold(XYZ::new(0.0, 0.0, 0.0), |sum, index| {
        sum + endpoints[*index].point
    }) / cluster.len() as f32
}

fn finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
