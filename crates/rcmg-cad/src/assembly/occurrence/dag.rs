use alloc::{collections::{BTreeMap, BTreeSet}, vec::Vec};

use super::{
    super::{AssemblyId, ComponentId},
    types::{AssemblyOccurrence, OccurrenceDagError, OccurrenceTarget},
};

/// 共享装配定义及 occurrence 链接组成的有向无环图。
#[derive(Debug, Clone)]
pub struct AssemblyOccurrenceDag {
    pub(super) root: AssemblyId,
    pub(super) definitions: BTreeSet<AssemblyId>,
    pub(super) occurrences: BTreeMap<ComponentId, AssemblyOccurrence>,
    pub(super) children: BTreeMap<AssemblyId, Vec<ComponentId>>,
}

impl AssemblyOccurrenceDag {
    /// 创建只包含根定义的 occurrence DAG。
    pub fn new(root: AssemblyId) -> Self {
        let mut definitions = BTreeSet::new();
        definitions.insert(root);
        Self {
            root,
            definitions,
            occurrences: BTreeMap::new(),
            children: BTreeMap::new(),
        }
    }

    /// 返回根装配定义。
    pub const fn root(&self) -> AssemblyId {
        self.root
    }

    /// 登记可被 occurrence 引用的共享装配定义。
    pub fn add_assembly_definition(
        &mut self,
        id: AssemblyId,
    ) -> Result<(), OccurrenceDagError> {
        if !self.definitions.insert(id) {
            return Err(OccurrenceDagError::DuplicateAssemblyDefinition(id));
        }
        Ok(())
    }

    /// 删除既无 children 又未被引用的非根装配定义。
    pub fn remove_assembly_definition(
        &mut self,
        id: AssemblyId,
    ) -> Result<(), OccurrenceDagError> {
        if id == self.root {
            return Err(OccurrenceDagError::CannotRemoveRootDefinition);
        }
        if !self.definitions.contains(&id) {
            return Err(OccurrenceDagError::MissingAssemblyDefinition(id));
        }
        if self.children.get(&id).is_some_and(|children| !children.is_empty()) {
            return Err(OccurrenceDagError::DefinitionOwnsOccurrences(id));
        }
        if self.occurrences.values().any(|item| item.target == OccurrenceTarget::Assembly(id)) {
            return Err(OccurrenceDagError::DefinitionIsReferenced(id));
        }
        self.children.remove(&id);
        self.definitions.remove(&id);
        Ok(())
    }

    /// 添加零件或子装配 occurrence，并拒绝定义依赖环。
    pub fn add_occurrence(
        &mut self,
        occurrence: AssemblyOccurrence,
    ) -> Result<(), OccurrenceDagError> {
        if self.occurrences.contains_key(&occurrence.id) {
            return Err(OccurrenceDagError::DuplicateOccurrence(occurrence.id));
        }
        if !self.definitions.contains(&occurrence.owner) {
            return Err(OccurrenceDagError::MissingAssemblyDefinition(occurrence.owner));
        }
        if let OccurrenceTarget::Assembly(target) = occurrence.target {
            if !self.definitions.contains(&target) {
                return Err(OccurrenceDagError::MissingAssemblyDefinition(target));
            }
            if target == occurrence.owner || self.definition_reaches(target, occurrence.owner) {
                return Err(OccurrenceDagError::AssemblyCycle {
                    owner: occurrence.owner,
                    target,
                });
            }
        }
        self.children.entry(occurrence.owner).or_default().push(occurrence.id);
        self.occurrences.insert(occurrence.id, occurrence);
        Ok(())
    }

    /// 移除 occurrence 链接，不删除其目标定义。
    pub fn remove_occurrence(
        &mut self,
        id: ComponentId,
    ) -> Result<AssemblyOccurrence, OccurrenceDagError> {
        let occurrence = self.occurrences.get(&id).copied()
            .ok_or(OccurrenceDagError::MissingOccurrence(id))?;
        if let Some(children) = self.children.get_mut(&occurrence.owner) {
            children.retain(|child| *child != id);
        }
        Ok(self.occurrences.remove(&id).expect("已验证 occurrence"))
    }

    fn definition_reaches(&self, start: AssemblyId, target: AssemblyId) -> bool {
        let mut pending = Vec::from([start]);
        let mut visited = BTreeSet::new();
        while let Some(current) = pending.pop() {
            if current == target {
                return true;
            }
            if !visited.insert(current) {
                continue;
            }
            for occurrence_id in self.children.get(&current).into_iter().flatten() {
                if let Some(AssemblyOccurrence {
                    target: OccurrenceTarget::Assembly(child), ..
                }) = self.occurrences.get(occurrence_id)
                {
                    pending.push(*child);
                }
            }
        }
        false
    }
}
