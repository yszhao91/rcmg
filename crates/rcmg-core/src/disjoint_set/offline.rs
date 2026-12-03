//! 时间段树与回滚并查集组合的离线动态连通求解。

use alloc::{collections::BTreeMap, vec::Vec};

use crate::{SegmentTreeSchedule, SegmentTreeScheduleError, SegmentTreeScheduleVisitor};

use super::{DisjointSetError, RollbackDisjointSet, RollbackSnapshot};

/// 无向动态连通操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicConnectivityOperation {
    /// 激活一条边；重复激活按多重边处理。
    AddEdge {
        /// 边的第一个顶点索引。
        left: usize,
        /// 边的第二个顶点索引。
        right: usize,
    },
    /// 移除最近一次尚未配对的同名边。
    RemoveEdge {
        /// 边的第一个顶点索引。
        left: usize,
        /// 边的第二个顶点索引。
        right: usize,
    },
    /// 查询当前两个顶点是否连通。
    QueryConnected {
        /// 查询的第一个顶点索引。
        left: usize,
        /// 查询的第二个顶点索引。
        right: usize,
    },
}

/// 一次连通查询的确定性结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicConnectivityAnswer {
    /// 查询在原操作序列中的位置。
    pub operation_index: usize,
    /// 两个顶点在该时间点是否连通。
    pub connected: bool,
}

/// 离线动态连通输入或内部状态错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfflineDynamicConnectivityError {
    /// 操作引用了不存在的顶点。
    VertexOutOfBounds {
        /// 操作位置。
        operation_index: usize,
        /// 非法顶点索引。
        vertex: usize,
        /// 顶点总数。
        vertex_count: usize,
    },
    /// 移除操作没有可配对的活动边。
    RemoveInactiveEdge {
        /// 操作位置。
        operation_index: usize,
        /// 规范化后的较小端点。
        left: usize,
        /// 规范化后的较大端点。
        right: usize,
    },
    /// 回滚并查集拒绝了内部快照。
    Rollback(DisjointSetError),
    /// 时间段树拒绝了内部有效区间或容量。
    Schedule(SegmentTreeScheduleError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Edge {
    left: usize,
    right: usize,
}

impl Edge {
    const fn new(left: usize, right: usize) -> Self {
        if left <= right {
            Self { left, right }
        } else {
            Self {
                left: right,
                right: left,
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EdgeInterval {
    edge: Edge,
    start: usize,
    end: usize,
}

/// 对完整操作序列求解动态连通查询。
///
/// 边增加和删除先转换为半开有效区间，再登记到时间段树节点。深度优先遍历节点时
/// 使用回滚并查集维护当前有效边，复杂度为 `O((m + q) log m log n)` 的保守上界。
pub fn solve_offline_dynamic_connectivity(
    vertex_count: usize,
    operations: &[DynamicConnectivityOperation],
) -> Result<Vec<DynamicConnectivityAnswer>, OfflineDynamicConnectivityError> {
    validate_vertices(vertex_count, operations)?;
    if operations.is_empty() {
        return Ok(Vec::new());
    }
    let intervals = collect_intervals(operations)?;
    let mut schedule = SegmentTreeSchedule::new(operations.len())
        .map_err(OfflineDynamicConnectivityError::Schedule)?;
    for interval in intervals {
        if interval.start < interval.end {
            schedule
                .insert(interval.start..interval.end, interval.edge)
                .map_err(OfflineDynamicConnectivityError::Schedule)?;
        }
    }
    let mut disjoint_set = RollbackDisjointSet::with_len(vertex_count);
    let mut answers = Vec::new();
    let mut visitor = ConnectivityVisitor {
        operations,
        disjoint_set: &mut disjoint_set,
        answers: &mut answers,
    };
    schedule.traverse(&mut visitor)?;
    Ok(answers)
}

fn validate_vertices(
    vertex_count: usize,
    operations: &[DynamicConnectivityOperation],
) -> Result<(), OfflineDynamicConnectivityError> {
    for (operation_index, operation) in operations.iter().enumerate() {
        let (left, right) = endpoints(*operation);
        for vertex in [left, right] {
            if vertex >= vertex_count {
                return Err(OfflineDynamicConnectivityError::VertexOutOfBounds {
                    operation_index,
                    vertex,
                    vertex_count,
                });
            }
        }
    }
    Ok(())
}

fn collect_intervals(
    operations: &[DynamicConnectivityOperation],
) -> Result<Vec<EdgeInterval>, OfflineDynamicConnectivityError> {
    let mut starts: BTreeMap<Edge, Vec<usize>> = BTreeMap::new();
    let mut intervals = Vec::new();
    for (operation_index, operation) in operations.iter().enumerate() {
        match *operation {
            DynamicConnectivityOperation::AddEdge { left, right } => {
                starts
                    .entry(Edge::new(left, right))
                    .or_default()
                    .push(operation_index);
            }
            DynamicConnectivityOperation::RemoveEdge { left, right } => {
                let edge = Edge::new(left, right);
                let start = starts.get_mut(&edge).and_then(Vec::pop).ok_or(
                    OfflineDynamicConnectivityError::RemoveInactiveEdge {
                        operation_index,
                        left: edge.left,
                        right: edge.right,
                    },
                )?;
                intervals.push(EdgeInterval {
                    edge,
                    start,
                    end: operation_index,
                });
            }
            DynamicConnectivityOperation::QueryConnected { .. } => {}
        }
    }
    for (edge, edge_starts) in starts {
        intervals.extend(edge_starts.into_iter().map(|start| EdgeInterval {
            edge,
            start,
            end: operations.len(),
        }));
    }
    Ok(intervals)
}

struct ConnectivityVisitor<'a> {
    operations: &'a [DynamicConnectivityOperation],
    disjoint_set: &'a mut RollbackDisjointSet,
    answers: &'a mut Vec<DynamicConnectivityAnswer>,
}

impl SegmentTreeScheduleVisitor<Edge> for ConnectivityVisitor<'_> {
    type Checkpoint = RollbackSnapshot;
    type Error = OfflineDynamicConnectivityError;

    fn checkpoint(&mut self) -> Self::Checkpoint {
        self.disjoint_set.snapshot()
    }

    fn apply(&mut self, edge: &Edge) -> Result<(), Self::Error> {
        self.disjoint_set
            .union(edge.left, edge.right)
            .map_err(OfflineDynamicConnectivityError::Rollback)?;
        Ok(())
    }

    fn visit_leaf(&mut self, index: usize) -> Result<(), Self::Error> {
        if let DynamicConnectivityOperation::QueryConnected { left, right } = self.operations[index]
        {
            self.answers.push(DynamicConnectivityAnswer {
                operation_index: index,
                connected: self
                    .disjoint_set
                    .connected(left, right)
                    .map_err(OfflineDynamicConnectivityError::Rollback)?,
            });
        }
        Ok(())
    }

    fn rollback(&mut self, checkpoint: Self::Checkpoint) -> Result<(), Self::Error> {
        self.disjoint_set
            .rollback(checkpoint)
            .map_err(OfflineDynamicConnectivityError::Rollback)
    }
}

const fn endpoints(operation: DynamicConnectivityOperation) -> (usize, usize) {
    match operation {
        DynamicConnectivityOperation::AddEdge { left, right }
        | DynamicConnectivityOperation::RemoveEdge { left, right }
        | DynamicConnectivityOperation::QueryConnected { left, right } => (left, right),
    }
}
