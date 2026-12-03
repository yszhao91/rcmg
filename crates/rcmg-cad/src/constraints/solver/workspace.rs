//! CAD 连通区域到非线性最小二乘工作区的生命周期映射。

use alloc::{collections::BTreeMap, vec::Vec};
use core::fmt;
use rcmg_optim::least_squares::LeastSquaresWorkspace;

use super::graph::ConstraintRegion;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct RegionWorkspaceKey {
    entities: Vec<usize>,
    constraints: Vec<usize>,
}

/// 可由编辑会话跨求解器重建持有的 CAD 约束数值工作区。
#[derive(Default)]
pub struct ConstraintSolveWorkspace {
    graph_revision: Option<u64>,
    regions: BTreeMap<RegionWorkspaceKey, LeastSquaresWorkspace>,
}

impl fmt::Debug for ConstraintSolveWorkspace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ConstraintSolveWorkspace")
            .field("graph_revision", &self.graph_revision)
            .field("region_count", &self.regions.len())
            .finish()
    }
}

impl ConstraintSolveWorkspace {
    /// 丢弃全部区域模式和线性符号状态。
    pub fn clear(&mut self) {
        self.graph_revision = None;
        self.regions.clear();
    }

    /// 当前缓存的稳定区域数量。
    pub fn region_count(&self) -> usize {
        self.regions.len()
    }

    pub(super) fn synchronize_revision(&mut self, graph_revision: u64) {
        if self.graph_revision != Some(graph_revision) {
            self.regions.clear();
            self.graph_revision = Some(graph_revision);
        }
    }

    pub(super) fn for_region(&mut self, region: &ConstraintRegion) -> &mut LeastSquaresWorkspace {
        let key = RegionWorkspaceKey {
            entities: region.entity_ids.iter().map(|entity| entity.0).collect(),
            constraints: region.constraint_indices.clone(),
        };
        self.regions.entry(key).or_default()
    }
}
