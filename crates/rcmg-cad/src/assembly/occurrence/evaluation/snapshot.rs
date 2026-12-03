use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use rcmg_geometry::CoordinateSystem;

use crate::assembly::component::ComponentId;

use super::super::{AssemblyOccurrenceDag, OccurrencePath};
use super::super::state::{OccurrenceStateStore, OccurrenceSuppression};
use super::super::versioned::VersionedOccurrenceSnapshot;
use super::{EvaluatedOccurrence, OccurrenceEvaluationError};

/// 面向渲染、拾取、BOM 和求解器的只读路径求值快照。
#[derive(Debug, Clone, Default)]
pub struct EvaluatedOccurrenceSnapshot {
    instances: BTreeMap<OccurrencePath, EvaluatedOccurrence>,
    by_occurrence: BTreeMap<ComponentId, Vec<OccurrencePath>>,
}

impl EvaluatedOccurrenceSnapshot {
    /// 从权威结构和状态构建确定性求值快照。
    pub fn evaluate(
        structure: &AssemblyOccurrenceDag,
        state: &OccurrenceStateStore,
        root_transform: CoordinateSystem,
    ) -> Result<Self, OccurrenceEvaluationError> {
        let structure_report = structure.validate();
        if !structure_report.is_valid() {
            return Err(OccurrenceEvaluationError::InvalidStructure(structure_report));
        }
        let state_report = state.validate(structure);
        if !state_report.is_valid() {
            return Err(OccurrenceEvaluationError::InvalidState(state_report));
        }

        let mut result = Self::default();
        let mut failure = None;
        structure.depth_first_expand(|occurrence, path| {
            if failure.is_some() {
                return;
            }
            let mut parent_path = path.clone();
            parent_path.instances.pop();
            let parent = if parent_path.instances.is_empty() {
                None
            } else {
                match result.instances.get(&parent_path) {
                    Some(parent) => Some(parent),
                    None => {
                        failure = Some(OccurrenceEvaluationError::MissingParent(parent_path));
                        return;
                    }
                }
            };
            let resolved = match state.resolve_path(structure, path) {
                Ok(value) => value,
                Err(error) => {
                    failure = Some(OccurrenceEvaluationError::State(error));
                    return;
                }
            };
            let parent_world = parent
                .map(|item| item.world_transform)
                .unwrap_or(root_transform);
            let parent_suppressed = parent
                .is_some_and(|item| item.effective_suppressed);
            let parent_visible = parent
                .is_none_or(|item| item.effective_visible);
            let evaluated = EvaluatedOccurrence {
                path: path.clone(),
                occurrence: *occurrence,
                world_transform: parent_world.compose(&resolved.local_transform),
                effective_suppressed: parent_suppressed
                    || resolved.suppression == OccurrenceSuppression::Suppressed,
                effective_visible: parent_visible && resolved.is_visible(),
                state: resolved,
            };
            result.by_occurrence.entry(occurrence.id).or_default().push(path.clone());
            result.instances.insert(path.clone(), evaluated);
        });
        if let Some(error) = failure {
            return Err(error);
        }
        Ok(result)
    }

    /// 从版本化领域快照构建求值快照。
    pub fn from_versioned(
        snapshot: &VersionedOccurrenceSnapshot,
        root_transform: CoordinateSystem,
    ) -> Result<Self, OccurrenceEvaluationError> {
        Self::evaluate(snapshot.structure(), snapshot.state(), root_transform)
    }

    /// 查询具体路径。
    pub fn get(&self, path: &OccurrencePath) -> Option<&EvaluatedOccurrence> {
        self.instances.get(path)
    }

    /// 查询共享 occurrence 在所有展开位置的稳定路径。
    pub fn paths_for_occurrence(&self, id: ComponentId) -> &[OccurrencePath] {
        self.by_occurrence.get(&id).map(Vec::as_slice).unwrap_or(&[])
    }

    /// 按路径稳定顺序遍历全部实例。
    pub fn iter(&self) -> impl Iterator<Item = &EvaluatedOccurrence> {
        self.instances.values()
    }

    /// 遍历有效可见实例。
    pub fn visible(&self) -> impl Iterator<Item = &EvaluatedOccurrence> {
        self.instances.values().filter(|item| item.effective_visible)
    }

    /// 返回展开实例数量。
    pub fn len(&self) -> usize {
        self.instances.len()
    }

    /// 判断快照是否为空。
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }
}
