use alloc::vec::Vec;

use super::super::{AssemblyId, ComponentId, PartId};

/// occurrence 引用的共享定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OccurrenceTarget {
    /// 共享零件定义。
    Part(PartId),
    /// 共享子装配定义。
    Assembly(AssemblyId),
}

/// 一个由 `ComponentId` 唯一标识的装配 occurrence。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssemblyOccurrence {
    /// occurrence 稳定身份。
    pub id: ComponentId,
    /// 拥有该 occurrence 的装配定义。
    pub owner: AssemblyId,
    /// 被实例化的零件或子装配定义。
    pub target: OccurrenceTarget,
}

/// 从根装配展开到 occurrence 的稳定实例路径。
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OccurrencePath {
    /// 从外到内的 occurrence ID 序列。
    pub instances: Vec<ComponentId>,
}

impl OccurrencePath {
    /// 创建根定义路径。
    pub fn root() -> Self {
        Self { instances: Vec::new() }
    }

    /// 创建追加一个实例后的路径。
    pub fn child(&self, occurrence: ComponentId) -> Self {
        let mut instances = self.instances.clone();
        instances.push(occurrence);
        Self { instances }
    }

    /// 返回实例深度。
    pub fn depth(&self) -> usize {
        self.instances.len()
    }
}

/// occurrence DAG 规模统计。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OccurrenceDagStatistics {
    /// 装配定义数量。
    pub assembly_definitions: usize,
    /// occurrence 总数。
    pub occurrences: usize,
    /// 零件 occurrence 数量。
    pub part_occurrences: usize,
    /// 子装配 occurrence 数量。
    pub assembly_occurrences: usize,
}

/// occurrence DAG 编辑或查询错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OccurrenceDagError {
    /// 装配定义已经登记。
    DuplicateAssemblyDefinition(AssemblyId),
    /// 装配定义未登记。
    MissingAssemblyDefinition(AssemblyId),
    /// occurrence ID 已存在。
    DuplicateOccurrence(ComponentId),
    /// occurrence 不存在。
    MissingOccurrence(ComponentId),
    /// 子装配引用会形成定义依赖环。
    AssemblyCycle {
        /// occurrence owner 定义。
        owner: AssemblyId,
        /// 被引用的子装配定义。
        target: AssemblyId,
    },
    /// 根装配定义不可移除。
    CannotRemoveRootDefinition,
    /// 定义仍拥有 occurrence。
    DefinitionOwnsOccurrences(AssemblyId),
    /// 定义仍被其他 occurrence 引用。
    DefinitionIsReferenced(AssemblyId),
    /// 内部依赖图不再是 DAG。
    CorruptDefinitionCycle,
    /// 路径为空，未指向任何 occurrence。
    EmptyOccurrencePath,
    /// 路径中的 occurrence 不属于预期装配定义。
    PathOwnerMismatch {
        /// 路径元素。
        occurrence: ComponentId,
        /// 根据上一级目标推导出的 owner。
        expected: AssemblyId,
        /// occurrence 实际 owner。
        actual: AssemblyId,
    },
    /// 路径试图继续穿过零件 occurrence。
    PathContinuesThroughPart(ComponentId),
}
