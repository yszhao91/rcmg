//! CAD 实体 ID 到通用增量约束二部图的领域适配。

extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;
use rcmg_constraints::{
    ConstraintIncidenceGraph, ConstraintNodeId, ConstraintRegion as CoreConstraintRegion,
    ConstraintRegionSnapshot, IncidenceGraphError, VariableNodeId,
};

use crate::constraints::types::{Constraint, EntityId};

/// 可独立求解的 CAD 约束区域。
#[derive(Debug, Clone)]
pub struct ConstraintRegion {
    /// 区域稳定序号。
    pub id: usize,
    /// 构建区域时的图 revision。
    pub graph_revision: u64,
    /// 区域包含的全局实体。
    pub entity_ids: Vec<EntityId>,
    /// 区域包含的全局约束索引。
    pub constraint_indices: Vec<usize>,
}

/// CAD 约束图编辑错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintGraphEditError {
    /// 约束引用了尚未登记的实体。
    UnknownEntity(EntityId),
    /// 替换或删除目标约束不存在。
    UnknownConstraint(usize),
    /// 通用二部图拒绝了候选编辑。
    Incidence(IncidenceGraphError),
}

/// CAD 兼容视图；连通算法和双向邻接由 `rcmg-constraints` 唯一实现。
#[derive(Debug, Clone)]
pub struct ConstraintGraph {
    incidence: ConstraintIncidenceGraph,
    entity_count: usize,
    core_regions: ConstraintRegionSnapshot,
    regions: Vec<ConstraintRegion>,
}

impl Default for ConstraintGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl ConstraintGraph {
    /// 从 CAD 实体和约束建立通用二部图，孤立实体保留为独立区域。
    pub fn build(entity_count: usize, constraints: &[Constraint]) -> Self {
        let mut graph = Self::new();
        for entity in 0..entity_count {
            graph.insert_entity(EntityId(entity));
        }
        for (constraint_index, constraint) in constraints.iter().enumerate() {
            graph
                .insert_constraint(constraint_index, constraint)
                .expect("批量构建已预先登记全部实体");
        }
        graph.synchronize_regions();
        graph
    }

    /// 创建可增量维护的空图。
    pub fn new() -> Self {
        Self {
            incidence: ConstraintIncidenceGraph::new(),
            entity_count: 0,
            core_regions: ConstraintRegionSnapshot::default(),
            regions: Vec::new(),
        }
    }

    /// 登记新增实体，不立即重新切分区域。
    pub fn insert_entity(&mut self, entity: EntityId) {
        if self
            .incidence
            .insert_variable(VariableNodeId(entity.0 as u64))
        {
            self.entity_count = self.entity_count.max(entity.0.saturating_add(1));
        }
    }

    /// 登记新增约束及其实体关联，不立即重新切分区域。
    pub fn insert_constraint(
        &mut self,
        index: usize,
        constraint: &Constraint,
    ) -> Result<bool, ConstraintGraphEditError> {
        self.validate_constraint_entities(constraint)?;
        let constraint_id = ConstraintNodeId(index as u64);
        if !self.incidence.insert_constraint(constraint_id) {
            return Ok(false);
        }
        for entity in constraint.entity_ids() {
            if let Err(error) = self
                .incidence
                .connect(VariableNodeId(entity.0 as u64), constraint_id)
            {
                self.incidence.remove_constraint(constraint_id);
                return Err(ConstraintGraphEditError::Incidence(error));
            }
        }
        Ok(true)
    }

    /// 原子替换既有约束的全部实体关联。
    pub fn replace_constraint(
        &mut self,
        index: usize,
        constraint: &Constraint,
    ) -> Result<(), ConstraintGraphEditError> {
        self.validate_constraint_entities(constraint)?;
        let constraint_id = ConstraintNodeId(index as u64);
        if !self.incidence.contains_constraint(constraint_id) {
            return Err(ConstraintGraphEditError::UnknownConstraint(index));
        }
        let mut candidate = self.incidence.clone();
        candidate.remove_constraint(constraint_id);
        candidate.insert_constraint(constraint_id);
        for entity in constraint.entity_ids() {
            candidate
                .connect(VariableNodeId(entity.0 as u64), constraint_id)
                .map_err(ConstraintGraphEditError::Incidence)?;
        }
        self.incidence = candidate;
        Ok(())
    }

    /// 删除约束及其全部反向关联。
    pub fn remove_constraint(&mut self, index: usize) -> bool {
        self.incidence
            .remove_constraint(ConstraintNodeId(index as u64))
    }

    /// 仅在图 revision 变化后重新生成 CAD 区域视图。
    pub fn synchronize_regions(&mut self) {
        if !self.core_regions.synchronize(&self.incidence) {
            return;
        }
        self.regions = collect_regions(
            self.core_regions.regions(),
            self.core_regions.graph_revision(),
            self.entity_count,
        );
    }

    fn validate_constraint_entities(
        &self,
        constraint: &Constraint,
    ) -> Result<(), ConstraintGraphEditError> {
        for entity in constraint.entity_ids() {
            let variable = VariableNodeId(entity.0 as u64);
            if !self.incidence.contains_variable(variable) {
                return Err(ConstraintGraphEditError::UnknownEntity(entity));
            }
        }
        Ok(())
    }
}

fn collect_regions(
    core_regions: &[CoreConstraintRegion],
    graph_revision: u64,
    entity_count: usize,
) -> Vec<ConstraintRegion> {
    let mut regions = core_regions
        .iter()
        .cloned()
        .map(convert_region)
        .collect::<Vec<_>>();
    let assigned = regions
        .iter()
        .flat_map(|region| region.entity_ids.iter().copied())
        .collect::<BTreeSet<_>>();
    for entity in 0..entity_count {
        let id = EntityId(entity);
        if !assigned.contains(&id) {
            regions.push(ConstraintRegion {
                id: 0,
                graph_revision,
                entity_ids: vec![id],
                constraint_indices: Vec::new(),
            });
        }
    }
    regions.sort_by_key(|region| {
        region
            .entity_ids
            .first()
            .map_or(usize::MAX, |entity| entity.0)
    });
    for (id, region) in regions.iter_mut().enumerate() {
        region.id = id;
    }
    regions
}

impl ConstraintGraph {
    /// 返回通用图 revision，供 Jacobian 和符号分解缓存失效判断。
    pub fn revision(&self) -> u64 {
        self.incidence.revision()
    }

    /// 返回通用二部图只读视图。
    pub fn incidence(&self) -> &ConstraintIncidenceGraph {
        &self.incidence
    }

    /// 返回最近一次同步后的 CAD 连通区域。
    pub fn regions(&self) -> &[ConstraintRegion] {
        &self.regions
    }
}

fn convert_region(region: CoreConstraintRegion) -> ConstraintRegion {
    ConstraintRegion {
        id: 0,
        graph_revision: region.graph_revision,
        entity_ids: region
            .variables
            .into_iter()
            .map(|id| EntityId(id.0 as usize))
            .collect(),
        constraint_indices: region
            .constraints
            .into_iter()
            .map(|id| id.0 as usize)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{ConstraintGraph, ConstraintGraphEditError};
    use crate::constraints::types::{Constraint, EntityId};

    #[test]
    fn rejected_insert_keeps_graph_revision_and_edges_unchanged() {
        let mut graph = ConstraintGraph::new();
        graph.insert_entity(EntityId(0));
        let revision = graph.revision();

        let error = graph
            .insert_constraint(
                0,
                &Constraint::Coincident {
                    point_a: EntityId(0),
                    point_b: EntityId(1),
                },
            )
            .expect_err("未知实体必须在图写入前被拒绝");

        assert_eq!(error, ConstraintGraphEditError::UnknownEntity(EntityId(1)));
        assert_eq!(graph.revision(), revision);
        assert_eq!(graph.incidence().constraint_count(), 0);
        assert_eq!(graph.incidence().edge_count(), 0);
    }

    #[test]
    fn accepted_insert_builds_one_constraint_with_two_edges() {
        let mut graph = ConstraintGraph::new();
        graph.insert_entity(EntityId(0));
        graph.insert_entity(EntityId(1));

        assert!(
            graph
                .insert_constraint(
                    0,
                    &Constraint::Coincident {
                        point_a: EntityId(0),
                        point_b: EntityId(1),
                    },
                )
                .expect("已登记实体的约束必须可插入")
        );
        assert_eq!(graph.incidence().constraint_count(), 1);
        assert_eq!(graph.incidence().edge_count(), 2);
        assert!(!graph.insert_constraint(
            0,
            &Constraint::Coincident {
                point_a: EntityId(0),
                point_b: EntityId(1),
            },
        ).expect("重复约束应稳定返回 false"));
    }
}
