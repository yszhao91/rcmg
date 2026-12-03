use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use rcmg_core::RevisionId;

use super::{
    ExactLineageRelation, ExactMigrationResolution, ExactPersistentSubshapeId,
    ExactSubshapeLineage, ExactTopologyMigrationValidationReport, ExactTopologyNameTable,
};

/// 两个精确拓扑 revision 之间的显式子形演化图。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactTopologyMigration {
    /// 来源 revision。
    pub source_revision: RevisionId,
    /// 目标 revision。
    pub target_revision: RevisionId,
    /// 全部保留、修改、分裂、合并、生成和删除记录。
    pub records: Vec<ExactSubshapeLineage>,
}

impl ExactTopologyMigration {
    /// 创建空迁移图。
    pub fn new(source_revision: RevisionId, target_revision: RevisionId) -> Self {
        Self {
            source_revision,
            target_revision,
            records: Vec::new(),
        }
    }

    /// 追加演化记录。
    pub fn push(&mut self, record: ExactSubshapeLineage) {
        self.records.push(record);
    }

    /// 验证迁移图及两端名称表。
    pub fn validate(
        &self,
        source: &ExactTopologyNameTable,
        target: &ExactTopologyNameTable,
    ) -> ExactTopologyMigrationValidationReport {
        super::validation::validate_migration(self, source, target)
    }

    /// 查询一个来源身份的直接迁移结果。
    pub fn migrate(&self, source: &ExactPersistentSubshapeId) -> ExactMigrationResolution {
        let matching: Vec<_> = self
            .records
            .iter()
            .filter(|record| record.sources.contains(source))
            .collect();
        if matching.is_empty() {
            return ExactMigrationResolution::Missing;
        }
        if matching.len() > 1 {
            let values = matching
                .iter()
                .flat_map(|record| record.results.iter().cloned())
                .collect();
            return ExactMigrationResolution::Ambiguous(values);
        }
        let record = matching[0];
        if record.relation == ExactLineageRelation::Deleted || record.results.is_empty() {
            ExactMigrationResolution::Deleted
        } else if record.results.len() == 1 {
            ExactMigrationResolution::Unique(record.results[0].clone())
        } else {
            ExactMigrationResolution::Split(record.results.clone())
        }
    }

    pub(super) fn functional_map(
        &self,
    ) -> BTreeMap<ExactPersistentSubshapeId, Vec<ExactPersistentSubshapeId>> {
        let mut map = BTreeMap::new();
        for record in &self.records {
            for source in &record.sources {
                map.entry(source.clone())
                    .or_insert_with(Vec::new)
                    .extend(record.results.iter().cloned());
            }
        }
        for values in map.values_mut() {
            values.sort();
            values.dedup();
        }
        map
    }
}
