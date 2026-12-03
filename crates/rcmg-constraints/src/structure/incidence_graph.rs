//! 增量变量-约束二部图和确定性区域提取。

use std::collections::{BTreeMap, BTreeSet};

use super::region_partition;

/// 求解变量的稳定节点 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VariableNodeId(pub u64);

/// 约束方程组的稳定节点 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstraintNodeId(pub u64);

/// 一个可独立分析或求解的连通区域。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConstraintRegion {
    pub graph_revision: u64,
    pub variables: Vec<VariableNodeId>,
    pub constraints: Vec<ConstraintNodeId>,
}

impl ConstraintRegion {
    /// 区域是否不包含任何变量和约束。
    pub fn is_empty(&self) -> bool {
        self.variables.is_empty() && self.constraints.is_empty()
    }
}

/// 二部图操作错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncidenceGraphError {
    UnknownVariable(VariableNodeId),
    UnknownConstraint(ConstraintNodeId),
}

/// 支持增量编辑和区域约束求解的变量-约束二部图。
#[derive(Debug, Clone, Default)]
pub struct ConstraintIncidenceGraph {
    variables: BTreeMap<VariableNodeId, BTreeSet<ConstraintNodeId>>,
    constraints: BTreeMap<ConstraintNodeId, BTreeSet<VariableNodeId>>,
    edge_count: usize,
    revision: u64,
}

impl ConstraintIncidenceGraph {
    /// 创建空图。
    pub fn new() -> Self {
        Self::default()
    }

    /// 当前结构 revision，仅在实际变更时递增。
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn variable_count(&self) -> usize {
        self.variables.len()
    }

    pub fn constraint_count(&self) -> usize {
        self.constraints.len()
    }

    /// 判断变量节点是否已登记。
    pub fn contains_variable(&self, id: VariableNodeId) -> bool {
        self.variables.contains_key(&id)
    }

    /// 判断约束节点是否已登记。
    pub fn contains_constraint(&self, id: ConstraintNodeId) -> bool {
        self.constraints.contains_key(&id)
    }

    pub fn edge_count(&self) -> usize {
        self.edge_count
    }

    /// 按稳定 ID 枚举全部变量节点。
    pub fn variables(&self) -> impl Iterator<Item = VariableNodeId> + '_ {
        self.variables.keys().copied()
    }

    /// 按稳定 ID 枚举全部约束节点。
    pub fn constraints(&self) -> impl Iterator<Item = ConstraintNodeId> + '_ {
        self.constraints.keys().copied()
    }

    /// 插入变量；已存在时不改变 revision。
    pub fn insert_variable(&mut self, id: VariableNodeId) -> bool {
        if self.variables.contains_key(&id) {
            return false;
        }
        self.variables.insert(id, BTreeSet::new());
        self.bump_revision();
        true
    }

    /// 插入约束；已存在时不改变 revision。
    pub fn insert_constraint(&mut self, id: ConstraintNodeId) -> bool {
        if self.constraints.contains_key(&id) {
            return false;
        }
        self.constraints.insert(id, BTreeSet::new());
        self.bump_revision();
        true
    }

    /// 删除变量及其全部反向关联。
    pub fn remove_variable(&mut self, id: VariableNodeId) -> bool {
        let Some(neighbors) = self.variables.remove(&id) else {
            return false;
        };
        self.edge_count -= neighbors.len();
        for constraint in neighbors {
            if let Some(variables) = self.constraints.get_mut(&constraint) {
                variables.remove(&id);
            }
        }
        self.bump_revision();
        true
    }

    /// 删除约束及其全部反向关联。
    pub fn remove_constraint(&mut self, id: ConstraintNodeId) -> bool {
        let Some(neighbors) = self.constraints.remove(&id) else {
            return false;
        };
        self.edge_count -= neighbors.len();
        for variable in neighbors {
            if let Some(constraints) = self.variables.get_mut(&variable) {
                constraints.remove(&id);
            }
        }
        self.bump_revision();
        true
    }

    /// 建立变量和约束之间的关联。
    pub fn connect(
        &mut self,
        variable: VariableNodeId,
        constraint: ConstraintNodeId,
    ) -> Result<bool, IncidenceGraphError> {
        if !self.variables.contains_key(&variable) {
            return Err(IncidenceGraphError::UnknownVariable(variable));
        }
        if !self.constraints.contains_key(&constraint) {
            return Err(IncidenceGraphError::UnknownConstraint(constraint));
        }
        if !self
            .variables
            .get_mut(&variable)
            .expect("已验证变量")
            .insert(constraint)
        {
            return Ok(false);
        }
        self.constraints
            .get_mut(&constraint)
            .expect("已验证约束")
            .insert(variable);
        self.edge_count += 1;
        self.bump_revision();
        Ok(true)
    }

    /// 断开变量和约束之间的关联。
    pub fn disconnect(
        &mut self,
        variable: VariableNodeId,
        constraint: ConstraintNodeId,
    ) -> Result<bool, IncidenceGraphError> {
        let Some(variable_edges) = self.variables.get_mut(&variable) else {
            return Err(IncidenceGraphError::UnknownVariable(variable));
        };
        if !self.constraints.contains_key(&constraint) {
            return Err(IncidenceGraphError::UnknownConstraint(constraint));
        }
        if !variable_edges.remove(&constraint) {
            return Ok(false);
        }
        self.constraints
            .get_mut(&constraint)
            .expect("已验证约束")
            .remove(&variable);
        self.edge_count -= 1;
        self.bump_revision();
        Ok(true)
    }

    /// 查询一个约束关联的变量，顺序由稳定 ID 确定。
    pub fn variables_for_constraint(
        &self,
        id: ConstraintNodeId,
    ) -> Option<impl Iterator<Item = VariableNodeId> + '_> {
        self.constraints.get(&id).map(|items| items.iter().copied())
    }

    /// 查询一个变量关联的约束，顺序由稳定 ID 确定。
    pub fn constraints_for_variable(
        &self,
        id: VariableNodeId,
    ) -> Option<impl Iterator<Item = ConstraintNodeId> + '_> {
        self.variables.get(&id).map(|items| items.iter().copied())
    }

    /// 提取全部含约束的连通区域，结果顺序确定。
    pub fn regions(&self) -> Vec<ConstraintRegion> {
        region_partition::all_regions(self)
    }

    /// 从一组已修改变量提取完整影响区域。
    pub fn region_from_variables(
        &self,
        seeds: impl IntoIterator<Item = VariableNodeId>,
    ) -> Result<ConstraintRegion, IncidenceGraphError> {
        region_partition::region_from_variables(self, seeds)
    }

    fn bump_revision(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}
