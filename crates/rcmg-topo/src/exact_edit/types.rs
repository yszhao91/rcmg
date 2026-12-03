use crate::{BRepTopology, ExactBRepValidationReport};

/// 精确 B-Rep 各维元素数量。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExactBRepCounts {
    /// 顶点数量。
    pub vertices: usize,
    /// 边数量。
    pub edges: usize,
    /// 环数量。
    pub loops: usize,
    /// 面数量。
    pub faces: usize,
    /// 壳体数量。
    pub shells: usize,
    /// 实体数量。
    pub solids: usize,
    /// p-curve 数量。
    pub pcurves: usize,
}

impl ExactBRepCounts {
    pub(super) fn from_topology(topology: &BRepTopology) -> Self {
        Self {
            vertices: topology.vertices.len(),
            edges: topology.edges.len(),
            loops: topology.loops.len(),
            faces: topology.faces.len(),
            shells: topology.shells.len(),
            solids: topology.solids.len(),
            pcurves: topology.pcurves.len(),
        }
    }
}

/// 精确 B-Rep 事务提交错误。
#[derive(Debug, Clone)]
pub enum ExactBRepCommitError {
    /// 工作副本没有通过专业完整性验证。
    InvalidTopology(ExactBRepValidationReport),
}

/// 成功提交精确 B-Rep 事务后的报告。
#[derive(Debug, Clone)]
pub struct ExactBRepCommitReport {
    /// 提交前元素数量。
    pub before: ExactBRepCounts,
    /// 提交后元素数量。
    pub after: ExactBRepCounts,
    /// 包含警告但没有错误的验证报告。
    pub validation: ExactBRepValidationReport,
}
