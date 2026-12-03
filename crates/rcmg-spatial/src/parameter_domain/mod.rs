//! 曲线与曲面 Patch 的精确参数域候选索引。
//!
//! 参数域始终保留 `f64` 区间精度。曲面查询由 U/V 两棵区间树组合，
//! 避免将参数域强制降精度到面向屏幕空间的二维索引。

mod types;

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use rcmg_scalar::Interval64;

use crate::IntervalTree;

pub use types::{ParameterDomainError, SurfaceParameterPatch};

/// 曲线分段或 knot span 的稳定参数区间索引。
#[derive(Debug, Clone)]
pub struct CurveParameterIndex<I> {
    intervals: IntervalTree<I>,
}

impl<I: Ord + Clone> CurveParameterIndex<I> {
    /// 从稳定 ID 与闭参数区间构建不可变索引。
    pub fn build(
        entries: impl IntoIterator<Item = (I, Interval64)>,
    ) -> Result<Self, ParameterDomainError> {
        IntervalTree::build(entries)
            .map(|intervals| Self { intervals })
            .map_err(ParameterDomainError::PrimaryInterval)
    }

    /// 查询包含参数值的全部分段。
    pub fn query_parameter(&self, parameter: f64) -> Vec<&I> {
        self.intervals.query_parameter(parameter)
    }

    /// 查询与给定参数范围相交的全部分段。
    pub fn query_range(&self, range: Interval64) -> Vec<&I> {
        self.intervals.query_interval(range)
    }

    /// 返回稳定 ID 对应的参数范围。
    pub fn range(&self, id: &I) -> Option<Interval64> {
        self.intervals.interval(id)
    }

    /// 返回分段数量。
    pub fn len(&self) -> usize {
        self.intervals.len()
    }

    /// 判断索引是否为空。
    pub fn is_empty(&self) -> bool {
        self.intervals.is_empty()
    }
}

/// 曲面 Patch 的二维精确参数域索引。
#[derive(Debug, Clone)]
pub struct SurfaceParameterIndex<I> {
    u_intervals: IntervalTree<I>,
    v_intervals: IntervalTree<I>,
}

impl<I: Ord + Clone> SurfaceParameterIndex<I> {
    /// 从稳定 Patch 集合构建 U/V 正交区间索引。
    pub fn build(
        patches: impl IntoIterator<Item = SurfaceParameterPatch<I>>,
    ) -> Result<Self, ParameterDomainError> {
        let patches = patches.into_iter().collect::<Vec<_>>();
        let u_intervals =
            IntervalTree::build(patches.iter().map(|patch| (patch.id.clone(), patch.u)))
                .map_err(ParameterDomainError::PrimaryInterval)?;
        let v_intervals = IntervalTree::build(patches.into_iter().map(|patch| (patch.id, patch.v)))
            .map_err(ParameterDomainError::SecondaryInterval)?;
        Ok(Self {
            u_intervals,
            v_intervals,
        })
    }

    /// 查询包含 `(u, v)` 参数点的全部 Patch。
    pub fn query_parameter(&self, u: f64, v: f64) -> Vec<&I> {
        intersect_ids(
            self.u_intervals.query_parameter(u),
            self.v_intervals.query_parameter(v),
        )
    }

    /// 查询与给定 U/V 闭区间相交的全部 Patch。
    pub fn query_domain(&self, u: Interval64, v: Interval64) -> Vec<&I> {
        intersect_ids(
            self.u_intervals.query_interval(u),
            self.v_intervals.query_interval(v),
        )
    }

    /// 返回稳定 ID 对应的 U/V 参数域。
    pub fn domain(&self, id: &I) -> Option<(Interval64, Interval64)> {
        Some((
            self.u_intervals.interval(id)?,
            self.v_intervals.interval(id)?,
        ))
    }

    /// 返回 Patch 数量。
    pub fn len(&self) -> usize {
        self.u_intervals.len()
    }

    /// 判断索引是否为空。
    pub fn is_empty(&self) -> bool {
        self.u_intervals.is_empty()
    }
}

fn intersect_ids<'a, I: Ord>(first: Vec<&'a I>, second: Vec<&'a I>) -> Vec<&'a I> {
    let first = first.into_iter().collect::<BTreeSet<_>>();
    let mut result = second
        .into_iter()
        .filter(|id| first.contains(id))
        .collect::<Vec<_>>();
    result.sort_unstable();
    result
}
