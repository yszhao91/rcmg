//! CAD 约束结构分解的稳定诊断模型。

extern crate alloc;

use alloc::vec::Vec;

use crate::constraints::EntityId;

/// 一个实体中的标量自由度。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConstraintStructuralDof {
    /// 求解器实体标识。
    pub entity_id: EntityId,
    /// 实体参数展开后的局部自由度索引。
    pub local_dof: usize,
}

/// 一条约束中的标量残差方程。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConstraintStructuralEquation {
    /// 求解器全局约束索引。
    pub constraint_index: usize,
    /// 约束残差展开后的局部方程索引。
    pub equation_index: usize,
}

/// DM 分解中一个结构区域的领域映射。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConstraintStructuralPartition {
    /// 区域中的标量自由度。
    pub dofs: Vec<ConstraintStructuralDof>,
    /// 区域中的标量约束方程。
    pub equations: Vec<ConstraintStructuralEquation>,
}

/// 欠约束、良定和过约束区域及最大匹配证据摘要。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConstraintStructuralDecomposition {
    /// 最大二部匹配给出的结构秩。
    pub structural_rank: usize,
    /// 排除固定实体后的标量变量总数。
    pub variable_dof_count: usize,
    /// 排除 `Fixed` 记录后的标量方程总数。
    pub equation_count: usize,
    /// 最大匹配没有覆盖的变量数量。
    pub unmatched_variable_count: usize,
    /// 最大匹配没有覆盖的方程数量。
    pub unmatched_equation_count: usize,
    /// 从未匹配变量出发得到的欠约束区域。
    pub underconstrained: ConstraintStructuralPartition,
    /// 同时不属于欠约束和过约束的良定区域。
    pub well_constrained: ConstraintStructuralPartition,
    /// 从未匹配方程出发得到的过约束区域。
    pub overconstrained: ConstraintStructuralPartition,
}
