//! Radial-edge 可重放命令与原子批执行。

use super::{
    topology::RadialEdgeTopology,
    transaction::{RadialTopologyCommitError, RadialTopologyCommitReport},
    types::{
        RadialEdgeId, RadialFaceId, RadialLoopId, RadialLoopRole, RadialOrientation,
        RadialTopologyError, RadialUseId, RadialVertexId,
    },
};

/// 覆盖 radial-edge 公开编辑能力的稳定命令。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialTopologyCommand {
    /// 添加顶点。
    AddVertex {
        /// 新顶点稳定 ID。
        id: RadialVertexId,
    },
    /// 添加边。
    AddEdge {
        /// 新边稳定 ID。
        id: RadialEdgeId,
        /// 规范端点顺序。
        vertices: [RadialVertexId; 2],
    },
    /// 添加周期闭合边。
    AddClosedEdge {
        /// 新边稳定 ID。
        id: RadialEdgeId,
        /// 周期缝点顶点。
        vertex: RadialVertexId,
    },
    /// 添加面。
    AddFace {
        /// 新面稳定 ID。
        id: RadialFaceId,
    },
    /// 在面中添加 loop。
    AddLoop {
        /// 新 loop 稳定 ID。
        id: RadialLoopId,
        /// 所属面。
        face: RadialFaceId,
        /// 外边界或孔洞边界角色。
        role: RadialLoopRole,
    },
    /// 添加同时参与面环和径向环的 edge-use。
    AddUse {
        /// 新 edge-use 稳定 ID。
        id: RadialUseId,
        /// 被使用的几何边。
        edge: RadialEdgeId,
        /// 所属面内环。
        loop_id: RadialLoopId,
        /// 相对边规范端点顺序的方向。
        orientation: RadialOrientation,
    },
    /// 删除 edge-use。
    RemoveUse {
        /// 待删除 edge-use ID。
        id: RadialUseId,
    },
    /// 删除空 loop。
    RemoveLoop {
        /// 待删除 loop ID。
        id: RadialLoopId,
    },
    /// 删除空面。
    RemoveFace {
        /// 待删除面 ID。
        id: RadialFaceId,
    },
    /// 删除无 edge-use 的边。
    RemoveEdge {
        /// 待删除边 ID。
        id: RadialEdgeId,
    },
    /// 删除未被边引用的顶点。
    RemoveVertex {
        /// 待删除顶点 ID。
        id: RadialVertexId,
    },
}

impl RadialTopologyCommand {
    /// 面向 CLI、AI 和日志协议的稳定命令键。
    pub const fn key(self) -> &'static str {
        match self {
            Self::AddVertex { .. } => "topology.radial.vertex.add",
            Self::AddEdge { .. } => "topology.radial.edge.add",
            Self::AddClosedEdge { .. } => "topology.radial.edge.add_closed",
            Self::AddFace { .. } => "topology.radial.face.add",
            Self::AddLoop { .. } => "topology.radial.loop.add",
            Self::AddUse { .. } => "topology.radial.use.add",
            Self::RemoveUse { .. } => "topology.radial.use.remove",
            Self::RemoveLoop { .. } => "topology.radial.loop.remove",
            Self::RemoveFace { .. } => "topology.radial.face.remove",
            Self::RemoveEdge { .. } => "topology.radial.edge.remove",
            Self::RemoveVertex { .. } => "topology.radial.vertex.remove",
        }
    }

    /// 对指定拓扑执行单条命令。
    pub fn apply(self, topology: &mut RadialEdgeTopology) -> Result<(), RadialTopologyError> {
        match self {
            Self::AddVertex { id } => topology.add_vertex(id),
            Self::AddEdge { id, vertices } => topology.add_edge(id, vertices),
            Self::AddClosedEdge { id, vertex } => topology.add_closed_edge(id, vertex),
            Self::AddFace { id } => topology.add_face(id),
            Self::AddLoop { id, face, role } => topology.add_loop_with_role(id, face, role),
            Self::AddUse {
                id,
                edge,
                loop_id,
                orientation,
            } => topology.add_use(id, edge, loop_id, orientation),
            Self::RemoveUse { id } => topology.remove_use(id).map(|_| ()),
            Self::RemoveLoop { id } => topology.remove_loop(id).map(|_| ()),
            Self::RemoveFace { id } => topology.remove_face(id).map(|_| ()),
            Self::RemoveEdge { id } => topology.remove_edge(id).map(|_| ()),
            Self::RemoveVertex { id } => topology.remove_vertex(id).map(|_| ()),
        }
    }
}

/// 原子命令批执行失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RadialTopologyCommandBatchError {
    /// 某条命令未满足编辑前置条件。
    Command {
        /// 从零开始的命令序号。
        index: usize,
        /// 失败命令。
        command: RadialTopologyCommand,
        /// 领域错误。
        source: RadialTopologyError,
    },
    /// 全部命令执行后，暂存拓扑未通过提交验证。
    Commit(RadialTopologyCommitError),
}

/// 成功命令批的审计报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadialTopologyCommandBatchReport {
    /// 执行的命令数量。
    pub command_count: usize,
    /// 原子提交前后的实体统计。
    pub commit: RadialTopologyCommitReport,
}

/// 在单个拓扑事务中执行完整命令批。
pub fn apply_radial_topology_commands(
    topology: &mut RadialEdgeTopology,
    commands: &[RadialTopologyCommand],
) -> Result<RadialTopologyCommandBatchReport, RadialTopologyCommandBatchError> {
    let mut transaction = topology.transaction();
    for (index, command) in commands.iter().copied().enumerate() {
        command.apply(transaction.staged_mut()).map_err(|source| {
            RadialTopologyCommandBatchError::Command {
                index,
                command,
                source,
            }
        })?;
    }
    let commit = transaction
        .commit()
        .map_err(RadialTopologyCommandBatchError::Commit)?;
    Ok(RadialTopologyCommandBatchReport {
        command_count: commands.len(),
        commit,
    })
}
