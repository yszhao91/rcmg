//! 参数域 centered interval tree。
//!
//! 用于曲线 span、曲面 patch、求交候选和局部重参数化，不携带 CAD 领域语义。

mod build;
mod query;
mod types;

use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_scalar::Interval64;

pub use types::IntervalTreeError;
use types::IntervalTreeNode;

/// 保存稳定 ID 与有限闭区间的不可变参数域索引。
#[derive(Debug, Clone)]
pub struct IntervalTree<I> {
    pub(super) entries: Vec<(I, Interval64)>,
    locations: BTreeMap<I, usize>,
    nodes: Vec<IntervalTreeNode>,
    pub(super) root: Option<usize>,
}

impl<I: Ord + Clone> IntervalTree<I> {
    pub fn build(
        entries: impl IntoIterator<Item = (I, Interval64)>,
    ) -> Result<Self, IntervalTreeError> {
        let entries = entries.into_iter().collect::<Vec<_>>();
        let mut locations = BTreeMap::new();
        for (index, (id, interval)) in entries.iter().enumerate() {
            if !interval.lower().is_finite() || !interval.upper().is_finite() {
                return Err(IntervalTreeError::NonFiniteInterval);
            }
            if locations.insert(id.clone(), index).is_some() {
                return Err(IntervalTreeError::DuplicateId);
            }
        }
        let (nodes, root) = build::hierarchy(&entries);
        Ok(Self {
            entries,
            locations,
            nodes,
            root,
        })
    }

    /// 查询包含参数值的全部稳定 ID。
    pub fn query_parameter(&self, parameter: f64) -> Vec<&I> {
        query::point(self, parameter)
    }

    /// 查询与给定闭区间相交的全部稳定 ID。
    pub fn query_interval(&self, interval: Interval64) -> Vec<&I> {
        query::overlap(self, interval)
    }

    /// 查询同一闭区间索引，逐节点/条目向调用方计费；回调错误立即终止，不返回部分结果。
    /// 区间单位沿调用方原合同；ID借用到本树，不复制payload。预算/取消均由回调定义。
    pub fn query_interval_with<E>(
        &self,
        interval: Interval64,
        mut work: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<Vec<&I>, E> {
        query::overlap_with(self, interval, &mut work)
    }

    /// 借用流式访问命中ID，回调Continue表示继续、Break表示主动结束，Err仅表示工作回调失败。
    /// 顺序由树决定，不保证ID排序；主动结束得到的是前缀，不能当作完整查询或无命中。
    /// 逐节点/条目计费且不收集命中向量；ID寿命绑定本树，不复制payload。
    pub fn visit_interval_with<'a, E, B>(
        &'a self,
        interval: Interval64,
        mut work: impl FnMut(usize) -> Result<(), E>,
        mut visit: impl FnMut(&'a I) -> core::ops::ControlFlow<B>,
    ) -> Result<core::ops::ControlFlow<B>, E> {
        query::visit_overlap_with(self, interval, &mut work, &mut visit)
    }

    pub fn interval(&self, id: &I) -> Option<Interval64> {
        self.locations.get(id).map(|index| self.entries[*index].1)
    }
    /// 按构建输入序号借用原条目，O(1)，不经稳定ID映射查找。
    /// 序号仅在此不可变树的生命周期内有效；不是跨重建永久ID，越界返回None。
    /// 输入顺序原样保留；ID和区间仍由本树唯一持有，不复制payload。
    pub fn entry(&self, ordinal: usize) -> Option<(&I, Interval64)> {
        self.entries
            .get(ordinal)
            .map(|(id, interval)| (id, *interval))
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}
