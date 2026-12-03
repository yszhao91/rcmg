//! 按二部图 revision 失效的不可变约束区域快照。

use std::collections::BTreeMap;

use super::incidence_graph::{
    ConstraintIncidenceGraph, ConstraintNodeId, ConstraintRegion, VariableNodeId,
};
use super::region_partition;

/// 可由求解装配层显式同步和复用的区域分区快照。
#[derive(Debug, Clone, Default)]
pub struct ConstraintRegionSnapshot {
    initialized: bool,
    graph_revision: u64,
    regions: Vec<ConstraintRegion>,
    variable_regions: BTreeMap<VariableNodeId, usize>,
    constraint_regions: BTreeMap<ConstraintNodeId, usize>,
}

impl ConstraintRegionSnapshot {
    /// 从当前图构建完整快照。
    pub fn build(graph: &ConstraintIncidenceGraph) -> Self {
        let regions = region_partition::all_regions(graph);
        let mut variable_regions = BTreeMap::new();
        let mut constraint_regions = BTreeMap::new();
        for (region_index, region) in regions.iter().enumerate() {
            for variable in &region.variables {
                variable_regions.insert(*variable, region_index);
            }
            for constraint in &region.constraints {
                constraint_regions.insert(*constraint, region_index);
            }
        }
        Self {
            initialized: true,
            graph_revision: graph.revision(),
            regions,
            variable_regions,
            constraint_regions,
        }
    }

    /// 当前快照是否对应图的精确 revision。
    pub fn is_current_for(&self, graph: &ConstraintIncidenceGraph) -> bool {
        self.initialized && self.graph_revision == graph.revision()
    }

    /// 仅在 revision 变化时重建；返回是否发布了新快照。
    pub fn synchronize(&mut self, graph: &ConstraintIncidenceGraph) -> bool {
        if self.is_current_for(graph) {
            return false;
        }
        *self = Self::build(graph);
        true
    }

    /// 返回快照对应的图 revision。
    pub const fn graph_revision(&self) -> u64 {
        self.graph_revision
    }

    /// 返回确定性区域列表。
    pub fn regions(&self) -> &[ConstraintRegion] {
        &self.regions
    }

    /// 按稳定变量 ID 查询区域序号；孤立变量不属于含约束区域。
    pub fn region_index_for_variable(&self, id: VariableNodeId) -> Option<usize> {
        self.variable_regions.get(&id).copied()
    }

    /// 按稳定约束 ID 查询区域序号。
    pub fn region_index_for_constraint(&self, id: ConstraintNodeId) -> Option<usize> {
        self.constraint_regions.get(&id).copied()
    }

    /// 查询变量所属区域。
    pub fn region_for_variable(&self, id: VariableNodeId) -> Option<&ConstraintRegion> {
        self.region_index_for_variable(id)
            .and_then(|index| self.regions.get(index))
    }

    /// 查询约束所属区域。
    pub fn region_for_constraint(&self, id: ConstraintNodeId) -> Option<&ConstraintRegion> {
        self.region_index_for_constraint(id)
            .and_then(|index| self.regions.get(index))
    }
}
