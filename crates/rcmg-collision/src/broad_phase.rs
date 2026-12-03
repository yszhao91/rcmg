//! Sweep-and-Prune 宽相碰撞兼容门面。
//!
//! 端点排序、活动集维护和候选对生成统一由 `rcmg-spatial` 提供，
//! 本模块只保留碰撞领域的参数校验、边距扩张和资源上限合同。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;
use rcmg_spatial::{SweepAndPruneIndex, SweepAndPruneOptions as SpatialSweepOptions, SweepAxis};

/// 宽相候选对。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BroadPhasePair {
    /// 第一个包围盒索引。
    pub first: usize,
    /// 第二个包围盒索引。
    pub second: usize,
}

/// Sweep-and-prune 配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SweepAndPruneOptions {
    /// 包围盒比较时使用的非负安全边距。
    pub margin: f32,
    /// 候选对安全上限，防止退化输入耗尽内存。
    pub maximum_pairs: usize,
}

impl Default for SweepAndPruneOptions {
    fn default() -> Self {
        Self {
            margin: 0.0,
            maximum_pairs: usize::MAX,
        }
    }
}

/// 宽相输入或资源限制错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BroadPhaseError {
    /// 安全边距不是有限非负数。
    InvalidMargin,
    /// 指定索引的包围盒非法或为空。
    InvalidBounds { index: usize },
    /// 候选对数量超过配置上限。
    PairLimitExceeded { limit: usize },
    /// RCMG 空间索引拒绝了已经完成领域校验的输入。
    SpatialIndexFailure,
}

impl fmt::Display for BroadPhaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMargin => formatter.write_str("宽相安全边距必须是有限非负数"),
            Self::InvalidBounds { index } => write!(formatter, "包围盒 {index} 非法或为空"),
            Self::PairLimitExceeded { limit } => write!(formatter, "宽相候选对超过上限 {limit}"),
            Self::SpatialIndexFailure => formatter.write_str("RCMG 空间宽相索引构建失败"),
        }
    }
}

/// 使用 RCMG 统一 Sweep-and-Prune 后端生成确定性的潜在相交对。
pub fn sweep_and_prune_pairs(
    bounds: &[AABB],
    options: SweepAndPruneOptions,
) -> Result<Vec<BroadPhasePair>, BroadPhaseError> {
    if !options.margin.is_finite() || options.margin < 0.0 {
        return Err(BroadPhaseError::InvalidMargin);
    }
    for (index, bounds) in bounds.iter().enumerate() {
        if !valid_bounds(bounds) {
            return Err(BroadPhaseError::InvalidBounds { index });
        }
    }

    let spatial = SweepAndPruneIndex::build(
        bounds
            .iter()
            .enumerate()
            .map(|(index, bounds)| (index, expanded_bounds(bounds, options.margin))),
        SpatialSweepOptions { axis: SweepAxis::X },
    )
    .map_err(|_| BroadPhaseError::SpatialIndexFailure)?;
    let candidates = spatial.query_pairs();
    if candidates.len() > options.maximum_pairs {
        return Err(BroadPhaseError::PairLimitExceeded {
            limit: options.maximum_pairs,
        });
    }
    Ok(candidates
        .into_iter()
        .map(|(first, second)| BroadPhasePair {
            first: *first,
            second: *second,
        })
        .collect())
}

fn expanded_bounds(bounds: &AABB, margin: f32) -> AABB {
    let half_margin = margin * 0.5;
    AABB::new(
        XYZ::new(
            bounds.min.x - half_margin,
            bounds.min.y - half_margin,
            bounds.min.z - half_margin,
        ),
        XYZ::new(
            bounds.max.x + half_margin,
            bounds.max.y + half_margin,
            bounds.max.z + half_margin,
        ),
    )
}

fn valid_bounds(bounds: &AABB) -> bool {
    bounds.min.x.is_finite()
        && bounds.min.y.is_finite()
        && bounds.min.z.is_finite()
        && bounds.max.x.is_finite()
        && bounds.max.y.is_finite()
        && bounds.max.z.is_finite()
        && bounds.min.x <= bounds.max.x
        && bounds.min.y <= bounds.max.y
        && bounds.min.z <= bounds.max.z
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use rcmg_core::XYZ;

    #[test]
    fn prunes_separated_bounds_and_orders_pairs() {
        let bounds = [
            AABB::new(XYZ::ZERO, XYZ::new(1.0, 1.0, 1.0)),
            AABB::new(XYZ::new(0.5, 0.5, 0.5), XYZ::new(2.0, 2.0, 2.0)),
            AABB::new(XYZ::new(4.0, 0.0, 0.0), XYZ::new(5.0, 1.0, 1.0)),
        ];
        assert_eq!(
            sweep_and_prune_pairs(&bounds, SweepAndPruneOptions::default()).unwrap(),
            vec![BroadPhasePair {
                first: 0,
                second: 1
            }]
        );
    }
}
