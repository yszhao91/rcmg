use alloc::{collections::{BTreeMap, BTreeSet}, vec::Vec};

use super::{
    dag::AssemblyOccurrenceDag,
    super::{AssemblyId, ComponentId},
    types::OccurrenceTarget,
};

/// occurrence DAG 验证问题类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OccurrenceValidationIssueKind {
    /// 根定义未登记。
    MissingRootDefinition,
    /// owner 装配定义未登记。
    MissingOwnerDefinition,
    /// 子装配 target 定义未登记。
    MissingTargetDefinition,
    /// children 索引引用不存在的 occurrence。
    MissingIndexedOccurrence,
    /// children 索引 owner 与 occurrence owner 不一致。
    IndexedOwnerMismatch,
    /// occurrence 未出现在 owner 的 children 索引中。
    OccurrenceNotIndexed,
    /// 同一个 occurrence 在 children 索引中重复出现。
    DuplicateChildLink,
    /// 装配定义依赖包含环。
    DefinitionCycle,
}

/// occurrence DAG 中可定位的问题实体。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OccurrenceValidationEntity {
    /// 装配定义。
    Assembly(AssemblyId),
    /// occurrence。
    Occurrence(ComponentId),
}

/// 一个 occurrence DAG 验证问题。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OccurrenceValidationIssue {
    /// 问题类型。
    pub kind: OccurrenceValidationIssueKind,
    /// 主要问题实体。
    pub entity: OccurrenceValidationEntity,
    /// 可用时提供关联实体。
    pub related: Option<OccurrenceValidationEntity>,
}

/// occurrence DAG 完整验证报告。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OccurrenceValidationReport {
    /// 全部结构问题。
    pub issues: Vec<OccurrenceValidationIssue>,
}

impl OccurrenceValidationReport {
    /// 没有发现问题时返回真。
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

impl AssemblyOccurrenceDag {
    /// 验证定义引用、children 反向索引、唯一归属和无环性。
    pub fn validate(&self) -> OccurrenceValidationReport {
        let mut issues = Vec::new();
        if !self.definitions.contains(&self.root) {
            push(&mut issues, OccurrenceValidationIssueKind::MissingRootDefinition,
                OccurrenceValidationEntity::Assembly(self.root), None);
        }
        let mut indexed_counts = BTreeMap::<ComponentId, usize>::new();
        for (owner, children) in &self.children {
            if !self.definitions.contains(owner) {
                push(&mut issues, OccurrenceValidationIssueKind::MissingOwnerDefinition,
                    OccurrenceValidationEntity::Assembly(*owner), None);
            }
            let mut local = BTreeSet::new();
            for id in children {
                *indexed_counts.entry(*id).or_default() += 1;
                if !local.insert(*id) {
                    push(&mut issues, OccurrenceValidationIssueKind::DuplicateChildLink,
                        OccurrenceValidationEntity::Occurrence(*id),
                        Some(OccurrenceValidationEntity::Assembly(*owner)));
                }
                match self.occurrences.get(id) {
                    None => push(&mut issues, OccurrenceValidationIssueKind::MissingIndexedOccurrence,
                        OccurrenceValidationEntity::Occurrence(*id),
                        Some(OccurrenceValidationEntity::Assembly(*owner))),
                    Some(occurrence) if occurrence.owner != *owner => push(
                        &mut issues, OccurrenceValidationIssueKind::IndexedOwnerMismatch,
                        OccurrenceValidationEntity::Occurrence(*id),
                        Some(OccurrenceValidationEntity::Assembly(*owner))),
                    Some(_) => {}
                }
            }
        }
        for occurrence in self.occurrences.values() {
            if !self.definitions.contains(&occurrence.owner) {
                push(&mut issues, OccurrenceValidationIssueKind::MissingOwnerDefinition,
                    OccurrenceValidationEntity::Occurrence(occurrence.id),
                    Some(OccurrenceValidationEntity::Assembly(occurrence.owner)));
            }
            if let OccurrenceTarget::Assembly(target) = occurrence.target
                && !self.definitions.contains(&target)
            {
                push(&mut issues, OccurrenceValidationIssueKind::MissingTargetDefinition,
                    OccurrenceValidationEntity::Occurrence(occurrence.id),
                    Some(OccurrenceValidationEntity::Assembly(target)));
            }
            match indexed_counts.get(&occurrence.id).copied().unwrap_or(0) {
                0 => push(&mut issues, OccurrenceValidationIssueKind::OccurrenceNotIndexed,
                    OccurrenceValidationEntity::Occurrence(occurrence.id),
                    Some(OccurrenceValidationEntity::Assembly(occurrence.owner))),
                1 => {}
                _ => push(&mut issues, OccurrenceValidationIssueKind::DuplicateChildLink,
                    OccurrenceValidationEntity::Occurrence(occurrence.id),
                    Some(OccurrenceValidationEntity::Assembly(occurrence.owner))),
            }
        }
        if issues.is_empty() && self.topological_definitions().is_err() {
            push(&mut issues, OccurrenceValidationIssueKind::DefinitionCycle,
                OccurrenceValidationEntity::Assembly(self.root), None);
        }
        OccurrenceValidationReport { issues }
    }
}

fn push(
    issues: &mut Vec<OccurrenceValidationIssue>,
    kind: OccurrenceValidationIssueKind,
    entity: OccurrenceValidationEntity,
    related: Option<OccurrenceValidationEntity>,
) {
    issues.push(OccurrenceValidationIssue { kind, entity, related });
}
