//! 将半开区间登记到对数个节点的通用时间段树调度结构。

use alloc::vec::Vec;
use core::ops::Range;

/// 时间段树定义或区间错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentTreeScheduleError {
    /// 节点数组容量计算溢出。
    DomainTooLarge,
    /// 半开区间为空、反向或超出离散域。
    InvalidInterval {
        /// 区间起点。
        start: usize,
        /// 区间终点。
        end: usize,
        /// 离散域长度。
        domain_len: usize,
    },
}

/// 深度优先遍历时间段树时的状态事务端口。
pub trait SegmentTreeScheduleVisitor<T> {
    /// 可用于恢复访问者状态的检查点。
    type Checkpoint;
    /// 应用、叶访问或回滚错误。
    type Error;

    /// 在进入节点前创建检查点。
    fn checkpoint(&mut self) -> Self::Checkpoint;
    /// 应用覆盖当前节点完整时间段的一项值。
    fn apply(&mut self, value: &T) -> Result<(), Self::Error>;
    /// 访问离散域中的一个叶位置。
    fn visit_leaf(&mut self, index: usize) -> Result<(), Self::Error>;
    /// 无论子树成功或失败都恢复到进入节点前的检查点。
    fn rollback(&mut self, checkpoint: Self::Checkpoint) -> Result<(), Self::Error>;
}

/// 固定离散域上的确定性区间段树调度。
///
/// 每个半开区间存入 `O(log n)` 个完全覆盖节点。结构不解释时间单位或值语义，
/// 领域算法通过 [`SegmentTreeScheduleVisitor`] 管理进入、叶访问和回滚状态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentTreeSchedule<T> {
    domain_len: usize,
    nodes: Vec<Vec<T>>,
    item_count: usize,
}

impl<T> SegmentTreeSchedule<T> {
    /// 创建固定长度离散域；空域合法且遍历为空操作。
    pub fn new(domain_len: usize) -> Result<Self, SegmentTreeScheduleError> {
        let node_count = domain_len
            .checked_mul(4)
            .ok_or(SegmentTreeScheduleError::DomainTooLarge)?;
        let nodes = (0..node_count).map(|_| Vec::new()).collect();
        Ok(Self {
            domain_len,
            nodes,
            item_count: 0,
        })
    }

    /// 返回离散域长度。
    pub const fn domain_len(&self) -> usize {
        self.domain_len
    }

    /// 返回已登记区间值数量；同一值在多个节点中的副本只计一次。
    pub const fn item_count(&self) -> usize {
        self.item_count
    }

    /// 返回是否没有登记任何区间值。
    pub const fn is_empty(&self) -> bool {
        self.item_count == 0
    }

    /// 清除全部区间值但保留离散域和节点容量。
    pub fn clear(&mut self) {
        for node in &mut self.nodes {
            node.clear();
        }
        self.item_count = 0;
    }

    /// 深度优先遍历整棵树，并保证每个已进入节点都会执行回滚。
    pub fn traverse<V>(&self, visitor: &mut V) -> Result<(), V::Error>
    where
        V: SegmentTreeScheduleVisitor<T>,
    {
        if self.domain_len == 0 {
            return Ok(());
        }
        self.traverse_node(1, 0, self.domain_len, visitor)
    }

    fn traverse_node<V>(
        &self,
        node: usize,
        start: usize,
        end: usize,
        visitor: &mut V,
    ) -> Result<(), V::Error>
    where
        V: SegmentTreeScheduleVisitor<T>,
    {
        let checkpoint = visitor.checkpoint();
        let mut result = Ok(());
        for value in &self.nodes[node] {
            if let Err(error) = visitor.apply(value) {
                result = Err(error);
                break;
            }
        }
        if result.is_ok() {
            result = if end - start == 1 {
                visitor.visit_leaf(start)
            } else {
                let middle = start + (end - start) / 2;
                self.traverse_node(node * 2, start, middle, visitor)
                    .and_then(|()| self.traverse_node(node * 2 + 1, middle, end, visitor))
            };
        }
        let rollback = visitor.rollback(checkpoint);
        result.and(rollback)
    }
}

impl<T: Clone> SegmentTreeSchedule<T> {
    /// 按登记顺序将值附加到覆盖半开区间的节点。
    pub fn insert(
        &mut self,
        interval: Range<usize>,
        value: T,
    ) -> Result<(), SegmentTreeScheduleError> {
        if interval.start >= interval.end || interval.end > self.domain_len {
            return Err(SegmentTreeScheduleError::InvalidInterval {
                start: interval.start,
                end: interval.end,
                domain_len: self.domain_len,
            });
        }
        self.insert_node(1, 0, self.domain_len, interval.start, interval.end, value);
        self.item_count += 1;
        Ok(())
    }

    fn insert_node(
        &mut self,
        node: usize,
        node_start: usize,
        node_end: usize,
        query_start: usize,
        query_end: usize,
        value: T,
    ) {
        if query_start <= node_start && node_end <= query_end {
            self.nodes[node].push(value);
            return;
        }
        let middle = node_start + (node_end - node_start) / 2;
        if query_start < middle && middle < query_end {
            self.insert_node(
                node * 2,
                node_start,
                middle,
                query_start,
                query_end,
                value.clone(),
            );
            self.insert_node(
                node * 2 + 1,
                middle,
                node_end,
                query_start,
                query_end,
                value,
            );
        } else if query_start < middle {
            self.insert_node(node * 2, node_start, middle, query_start, query_end, value);
        } else {
            self.insert_node(
                node * 2 + 1,
                middle,
                node_end,
                query_start,
                query_end,
                value,
            );
        }
    }
}
