use alloc::{collections::VecDeque, vec::Vec};

use super::{
    super::{AssemblyId, ComponentId, PartId},
    dag::AssemblyOccurrenceDag,
    types::{
        AssemblyOccurrence, OccurrenceDagError, OccurrenceDagStatistics, OccurrencePath,
        OccurrenceTarget,
    },
};

impl AssemblyOccurrenceDag {
    /// 返回根装配定义身份。
    pub fn root_definition(&self) -> AssemblyId {
        self.root
    }

    /// 查询 occurrence。
    pub fn occurrence(&self, id: ComponentId) -> Option<&AssemblyOccurrence> {
        self.occurrences.get(&id)
    }

    /// 验证稳定实例路径并返回末端 occurrence。
    pub fn resolve_path(
        &self,
        path: &OccurrencePath,
    ) -> Result<&AssemblyOccurrence, OccurrenceDagError> {
        if path.instances.is_empty() {
            return Err(OccurrenceDagError::EmptyOccurrencePath);
        }
        let mut expected_owner = self.root;
        let mut resolved = None;
        for (index, occurrence_id) in path.instances.iter().copied().enumerate() {
            let occurrence = self
                .occurrences
                .get(&occurrence_id)
                .ok_or(OccurrenceDagError::MissingOccurrence(occurrence_id))?;
            if occurrence.owner != expected_owner {
                return Err(OccurrenceDagError::PathOwnerMismatch {
                    occurrence: occurrence_id,
                    expected: expected_owner,
                    actual: occurrence.owner,
                });
            }
            let has_child = index + 1 < path.instances.len();
            if has_child {
                expected_owner = match occurrence.target {
                    OccurrenceTarget::Assembly(definition) => definition,
                    OccurrenceTarget::Part(_) => {
                        return Err(OccurrenceDagError::PathContinuesThroughPart(occurrence_id));
                    }
                };
            }
            resolved = Some(occurrence);
        }
        Ok(resolved.expect("非空路径必有末端 occurrence"))
    }

    /// 查询装配定义直接拥有的 occurrence，保持插入顺序。
    pub fn children(&self, definition: AssemblyId) -> Result<&[ComponentId], OccurrenceDagError> {
        if !self.definitions.contains(&definition) {
            return Err(OccurrenceDagError::MissingAssemblyDefinition(definition));
        }
        Ok(self
            .children
            .get(&definition)
            .map(Vec::as_slice)
            .unwrap_or(&[]))
    }

    /// 返回引用指定装配定义的全部 occurrence。
    pub fn where_used(&self, definition: AssemblyId) -> Vec<ComponentId> {
        self.occurrences
            .values()
            .filter(|item| item.target == OccurrenceTarget::Assembly(definition))
            .map(|item| item.id)
            .collect()
    }

    /// 返回引用指定零件定义的全部 occurrence。
    pub fn part_occurrences(&self, part: PartId) -> Vec<ComponentId> {
        self.occurrences
            .values()
            .filter(|item| item.target == OccurrenceTarget::Part(part))
            .map(|item| item.id)
            .collect()
    }

    /// 按 occurrence 路径展开根装配；共享定义不会被复制存储。
    pub fn depth_first_expand(
        &self,
        mut visitor: impl FnMut(&AssemblyOccurrence, &OccurrencePath),
    ) {
        self.expand_definition(self.root, &OccurrencePath::root(), &mut visitor);
    }

    /// 返回定义依赖的稳定拓扑顺序。
    pub fn topological_definitions(&self) -> Result<Vec<AssemblyId>, OccurrenceDagError> {
        let result = rcmg_core::directed_graph::topological_order(
            self.definitions.iter().copied(),
            |definition| {
                self.children
                    .get(definition)
                    .into_iter()
                    .flatten()
                    .filter_map(|id| self.occurrences.get(id))
                    .filter_map(|occurrence| match occurrence.target {
                        OccurrenceTarget::Assembly(target) => Some(target),
                        OccurrenceTarget::Part(_) => None,
                    })
            },
            VecDeque::new(),
        )
        .map_err(|_| OccurrenceDagError::CorruptDefinitionCycle)?;
        if result.complete {
            Ok(result.order)
        } else {
            Err(OccurrenceDagError::CorruptDefinitionCycle)
        }
    }

    /// 返回定义和 occurrence 规模统计。
    pub fn statistics(&self) -> OccurrenceDagStatistics {
        let part_occurrences = self
            .occurrences
            .values()
            .filter(|item| matches!(item.target, OccurrenceTarget::Part(_)))
            .count();
        OccurrenceDagStatistics {
            assembly_definitions: self.definitions.len(),
            occurrences: self.occurrences.len(),
            part_occurrences,
            assembly_occurrences: self.occurrences.len() - part_occurrences,
        }
    }

    fn expand_definition(
        &self,
        definition: AssemblyId,
        parent_path: &OccurrencePath,
        visitor: &mut impl FnMut(&AssemblyOccurrence, &OccurrencePath),
    ) {
        for id in self.children.get(&definition).into_iter().flatten() {
            let occurrence = &self.occurrences[id];
            let path = parent_path.child(*id);
            visitor(occurrence, &path);
            if let OccurrenceTarget::Assembly(child) = occurrence.target {
                self.expand_definition(child, &path, visitor);
            }
        }
    }
}
