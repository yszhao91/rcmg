//! Radial-edge 多步编辑的原子事务。

use super::{topology::RadialEdgeTopology, validation::RadialValidationReport};

/// Radial-edge 事务提交错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RadialTopologyCommitError {
    /// 暂存拓扑未通过完整结构验证。
    InvalidTopology(RadialValidationReport),
}

/// 在事务开始时完整克隆目标的急切快照事务。
///
/// 当前实现优先保证正确性和失败隔离；大型拓扑后续可替换为持久化页或操作日志，
/// 对外提交语义保持不变。
pub struct RadialTopologyTransaction<'a> {
    target: &'a mut RadialEdgeTopology,
    staged: RadialEdgeTopology,
}

/// Radial-edge 容器实体统计。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RadialTopologyStatistics {
    /// 顶点数量。
    pub vertices: usize,
    /// 几何边数量。
    pub edges: usize,
    /// 面数量。
    pub faces: usize,
    /// 面内环数量。
    pub loops: usize,
    /// 有向 edge-use 数量。
    pub uses: usize,
}

/// 原子提交前后的拓扑规模记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadialTopologyCommitReport {
    /// 提交前统计。
    pub before: RadialTopologyStatistics,
    /// 提交后统计。
    pub after: RadialTopologyStatistics,
}

impl RadialEdgeTopology {
    /// 创建多步编辑事务；未提交事务被丢弃时原拓扑不变。
    pub fn transaction(&mut self) -> RadialTopologyTransaction<'_> {
        let staged = self.clone();
        RadialTopologyTransaction {
            target: self,
            staged,
        }
    }

    /// 返回当前拓扑实体统计。
    pub fn statistics(&self) -> RadialTopologyStatistics {
        RadialTopologyStatistics {
            vertices: self.vertices.len(),
            edges: self.edges.len(),
            faces: self.faces.len(),
            loops: self.loops.len(),
            uses: self.uses.len(),
        }
    }
}

impl RadialTopologyTransaction<'_> {
    /// 只读查看暂存拓扑。
    pub fn staged(&self) -> &RadialEdgeTopology {
        &self.staged
    }

    /// 编辑暂存拓扑；所有已有编辑接口均可组合使用。
    pub fn staged_mut(&mut self) -> &mut RadialEdgeTopology {
        &mut self.staged
    }

    /// 验证并原子替换目标拓扑。
    pub fn commit(self) -> Result<RadialTopologyCommitReport, RadialTopologyCommitError> {
        let report = self.staged.validate();
        if !report.is_valid() {
            return Err(RadialTopologyCommitError::InvalidTopology(report));
        }
        let before = self.target.statistics();
        let after = self.staged.statistics();
        *self.target = self.staged;
        Ok(RadialTopologyCommitReport { before, after })
    }
}
