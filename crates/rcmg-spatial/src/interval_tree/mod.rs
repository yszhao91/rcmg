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

    pub fn interval(&self, id: &I) -> Option<Interval64> {
        self.locations.get(id).map(|index| self.entries[*index].1)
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
