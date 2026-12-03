//! 查询工作量是实际访问节点与输出候选，不是整个不可变数据集的条目数。
use core::fmt;
/// 实际查询工作类别；候选包括空间叶宽相误报，不能冒充精确几何命中。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialQueryWorkKind {
    Nodes,
    Candidates,
}
/// 共享端口的typed失败；任何超预算结果都不得当作截断成功。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialQueryWorkError {
    InvalidBounds,
    Limit {
        kind: SpatialQueryWorkKind,
        limit: usize,
        attempted: usize,
    },
    CounterOverflow,
}
impl fmt::Display for SpatialQueryWorkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBounds => f.write_str("空间查询范围必须有限且有序"),
            Self::Limit {
                kind,
                limit,
                attempted,
            } => write!(f, "空间查询{kind:?}预算{limit}不足，尝试{attempted}"),
            Self::CounterOverflow => f.write_str("空间查询工作计数溢出"),
        }
    }
}
/// 一次语义查询跨TLAS/BLAS共享额度；失败保留已实际完成的工作计数供诊断。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialQueryBudget {
    node_limit: usize,
    candidate_limit: usize,
    nodes: usize,
    candidates: usize,
}
impl SpatialQueryBudget {
    /// 零额度合法：空索引不做工作，非空查询在第一次实际访问前拒绝。
    pub const fn new(node_limit: usize, candidate_limit: usize) -> Self {
        Self {
            node_limit,
            candidate_limit,
            nodes: 0,
            candidates: 0,
        }
    }
    /// 已成功访问的节点数；拒绝尝试不记作已完成工作。
    pub const fn nodes_used(&self) -> usize {
        self.nodes
    }
    /// 已登记的叶候选数，包括保守误报，不在精筛后倒扣。
    pub const fn candidates_used(&self) -> usize {
        self.candidates
    }
    pub(crate) fn node(&mut self) -> Result<(), SpatialQueryWorkError> {
        charge(
            &mut self.nodes,
            self.node_limit,
            1,
            SpatialQueryWorkKind::Nodes,
        )
    }
    pub(crate) fn candidates(&mut self, count: usize) -> Result<(), SpatialQueryWorkError> {
        charge(
            &mut self.candidates,
            self.candidate_limit,
            count,
            SpatialQueryWorkKind::Candidates,
        )
    }
}
fn charge(
    value: &mut usize,
    limit: usize,
    count: usize,
    kind: SpatialQueryWorkKind,
) -> Result<(), SpatialQueryWorkError> {
    let next = value
        .checked_add(count)
        .ok_or(SpatialQueryWorkError::CounterOverflow)?;
    if next > limit {
        return Err(SpatialQueryWorkError::Limit {
            kind,
            limit,
            attempted: next,
        });
    }
    *value = next;
    Ok(())
}

/// 公共有界重叠输入门禁；空树也不能把非法范围伪装成无命中。
pub fn validate_bounds(bounds: &crate::AABB) -> Result<(), SpatialQueryWorkError> {
    if [
        (bounds.min.x, bounds.max.x),
        (bounds.min.y, bounds.max.y),
        (bounds.min.z, bounds.max.z),
    ]
    .into_iter()
    .all(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo <= hi)
    {
        Ok(())
    } else {
        Err(SpatialQueryWorkError::InvalidBounds)
    }
}
#[cfg(test)]
mod tests;
