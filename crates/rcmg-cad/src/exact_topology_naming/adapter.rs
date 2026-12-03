use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use super::{
    ExactPersistentSubshapeId, ExactTopologyMigration, ExactTopologyMigrationValidationReport,
    ExactTopologyNameTable,
};
use crate::{ExactFeatureKernelResult, ExactSubshapeReference};

/// 旧精确特征演化输出转换为权威迁移图时的错误。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactFeatureMigrationError {
    /// 来源签名引用没有登记持久名称。
    MissingSourceName(ExactSubshapeReference),
    /// 目标签名引用没有登记持久名称。
    MissingTargetName(ExactSubshapeReference),
    /// 同一来源在特征结果中出现多个演化结论。
    DuplicateSource(ExactPersistentSubshapeId),
    /// 生成的迁移图没有通过完整性检查。
    InvalidMigration(ExactTopologyMigrationValidationReport),
}

/// 把现有 `ExactFeatureKernelResult` 的 modified/generated/deleted 集合转换为完整迁移图。
///
/// 未出现在特征演化集合中的同名持久身份按 `Preserved` 处理。
pub fn migration_from_feature_result(
    source: &ExactTopologyNameTable,
    target: &ExactTopologyNameTable,
    result: &ExactFeatureKernelResult,
) -> Result<ExactTopologyMigration, ExactFeatureMigrationError> {
    let mut functional: BTreeMap<ExactPersistentSubshapeId, Vec<ExactPersistentSubshapeId>> =
        BTreeMap::new();
    for evolution in &result.modified {
        let source_id = source
            .identity_for_reference(&evolution.source)
            .cloned()
            .ok_or(ExactFeatureMigrationError::MissingSourceName(
                evolution.source,
            ))?;
        let targets = evolution
            .results
            .iter()
            .map(|reference| {
                target
                    .identity_for_reference(reference)
                    .cloned()
                    .ok_or(ExactFeatureMigrationError::MissingTargetName(*reference))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if functional.insert(source_id.clone(), targets).is_some() {
            return Err(ExactFeatureMigrationError::DuplicateSource(source_id));
        }
    }
    for reference in &result.deleted {
        let source_id = source
            .identity_for_reference(reference)
            .cloned()
            .ok_or(ExactFeatureMigrationError::MissingSourceName(*reference))?;
        if functional.insert(source_id.clone(), Vec::new()).is_some() {
            return Err(ExactFeatureMigrationError::DuplicateSource(source_id));
        }
    }
    for (source_id, _) in source.iter() {
        if !functional.contains_key(source_id) && target.get(source_id).is_some() {
            functional.insert(source_id.clone(), alloc::vec![source_id.clone()]);
        }
    }
    let mut generated = result
        .generated
        .iter()
        .map(|reference| {
            target
                .identity_for_reference(reference)
                .cloned()
                .ok_or(ExactFeatureMigrationError::MissingTargetName(*reference))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let produced: BTreeSet<_> = functional.values().flatten().cloned().collect();
    for (target_id, _) in target.iter() {
        if !produced.contains(target_id) && !generated.contains(target_id) {
            generated.push(target_id.clone());
        }
    }
    generated.sort();
    generated.dedup();
    let records = super::compose::normalized_records(functional, generated, source);
    let migration = ExactTopologyMigration {
        source_revision: source.revision_id(),
        target_revision: target.revision_id(),
        records,
    };
    let validation = migration.validate(source, target);
    if !validation.is_valid() {
        return Err(ExactFeatureMigrationError::InvalidMigration(validation));
    }
    Ok(migration)
}
