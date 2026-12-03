use alloc::collections::BTreeMap;
use rcmg_core::RevisionId;
use rcmg_topo::BRepTopology;

use super::{ExactNamedSubshape, ExactPersistentSubshapeId, ExactTopologyNameError};
use super::{ExactSubshapeLocator, ExactTopologySlot};
use crate::{
    ExactResolvedSubshape, ExactSubshapeReference, ExactSubshapeResolution,
    ExactSubshapeResolveOptions,
};

/// 单个 revision 的权威精确拓扑名称表。
#[derive(Debug, Clone)]
pub struct ExactTopologyNameTable {
    revision_id: RevisionId,
    entries: BTreeMap<ExactPersistentSubshapeId, ExactSubshapeLocator>,
}

impl ExactTopologyNameTable {
    /// 创建空名称表。
    pub fn new(revision_id: RevisionId) -> Self {
        Self {
            revision_id,
            entries: BTreeMap::new(),
        }
    }

    /// 返回名称表所属 revision。
    pub fn revision_id(&self) -> RevisionId {
        self.revision_id
    }

    /// 克隆名称和签名引用，并绑定到新的目标 revision。
    pub fn fork_to(&self, revision_id: RevisionId) -> Self {
        Self {
            revision_id,
            entries: self.entries.clone(),
        }
    }

    /// 登记已捕获的持久子形引用。
    pub fn insert(&mut self, named: ExactNamedSubshape) -> Result<(), ExactTopologyNameError> {
        if named.id.namespace.trim().is_empty() || named.id.name.trim().is_empty() {
            return Err(ExactTopologyNameError::EmptyName);
        }
        if named.id.kind != named.reference.kind {
            return Err(ExactTopologyNameError::KindMismatch);
        }
        if self.entries.contains_key(&named.id) {
            return Err(ExactTopologyNameError::DuplicateIdentity(named.id));
        }
        self.entries
            .insert(named.id, ExactSubshapeLocator::Signature(named.reference));
        Ok(())
    }

    /// 登记完整 B-Rep 子形的当前 revision 拓扑槽位。
    pub fn insert_slot(
        &mut self,
        id: ExactPersistentSubshapeId,
        slot: ExactTopologySlot,
    ) -> Result<(), ExactTopologyNameError> {
        if id.namespace.trim().is_empty() || id.name.trim().is_empty() {
            return Err(ExactTopologyNameError::EmptyName);
        }
        if id.kind != slot.kind {
            return Err(ExactTopologyNameError::KindMismatch);
        }
        if self.entries.contains_key(&id) {
            return Err(ExactTopologyNameError::DuplicateIdentity(id));
        }
        self.entries
            .insert(id, ExactSubshapeLocator::TopologySlot(slot));
        Ok(())
    }

    /// 查询持久身份对应的签名引用。
    pub fn get(&self, id: &ExactPersistentSubshapeId) -> Option<&ExactSubshapeLocator> {
        self.entries.get(id)
    }

    /// 替换已存在身份在当前 revision 的签名引用。
    pub fn replace(
        &mut self,
        id: &ExactPersistentSubshapeId,
        locator: ExactSubshapeLocator,
    ) -> Result<ExactSubshapeLocator, ExactTopologyNameError> {
        if id.kind != locator.kind() {
            return Err(ExactTopologyNameError::KindMismatch);
        }
        let value = self
            .entries
            .get_mut(id)
            .ok_or_else(|| ExactTopologyNameError::MissingIdentity(id.clone()))?;
        Ok(core::mem::replace(value, locator))
    }

    /// 删除当前 revision 中的持久身份。
    pub fn remove(
        &mut self,
        id: &ExactPersistentSubshapeId,
    ) -> Result<ExactSubshapeLocator, ExactTopologyNameError> {
        self.entries
            .remove(id)
            .ok_or_else(|| ExactTopologyNameError::MissingIdentity(id.clone()))
    }

    /// 按持久身份稳定顺序遍历名称表。
    pub fn iter(
        &self,
    ) -> impl Iterator<Item = (&ExactPersistentSubshapeId, &ExactSubshapeLocator)> {
        self.entries.iter()
    }

    /// 在当前 revision 拓扑中详细解析持久身份。
    pub fn resolve(
        &self,
        id: &ExactPersistentSubshapeId,
        topology: &BRepTopology,
        options: ExactSubshapeResolveOptions,
    ) -> Result<ExactSubshapeResolution, ExactTopologyNameError> {
        let locator = self
            .entries
            .get(id)
            .ok_or_else(|| ExactTopologyNameError::MissingIdentity(id.clone()))?;
        let ExactSubshapeLocator::Signature(reference) = locator else {
            return Err(ExactTopologyNameError::SignatureUnavailable(id.clone()));
        };
        Ok(reference.resolve_detailed(topology, options)?)
    }

    /// 将任意 locator 统一解析为当前 revision 的类型化拓扑槽位。
    pub fn resolve_slot(
        &self,
        id: &ExactPersistentSubshapeId,
        topology: &BRepTopology,
    ) -> Result<ExactTopologySlot, ExactTopologyNameError> {
        let locator = self
            .entries
            .get(id)
            .ok_or_else(|| ExactTopologyNameError::MissingIdentity(id.clone()))?;
        let slot = match locator {
            ExactSubshapeLocator::TopologySlot(slot) => *slot,
            ExactSubshapeLocator::Signature(reference) => {
                resolved_slot(reference.resolve(topology)?)
            }
        };
        if topology_contains_slot(topology, slot) {
            Ok(slot)
        } else {
            Err(ExactTopologyNameError::InvalidTopologySlot(slot))
        }
    }

    /// 返回在当前拓扑中唯一解析到指定槽位的全部持久身份。
    pub fn identities_for_shape(
        &self,
        topology: &BRepTopology,
        shape: ExactResolvedSubshape,
    ) -> alloc::vec::Vec<ExactPersistentSubshapeId> {
        let slot = resolved_slot(shape);
        self.entries
            .keys()
            .filter(|id| self.resolve_slot(id, topology).ok() == Some(slot))
            .cloned()
            .collect()
    }

    /// 按完整签名引用查找对应持久身份。
    pub fn identity_for_reference(
        &self,
        reference: &ExactSubshapeReference,
    ) -> Option<&ExactPersistentSubshapeId> {
        self.entries.iter().find_map(|(id, candidate)| {
            matches!(candidate, ExactSubshapeLocator::Signature(value) if value == reference)
                .then_some(id)
        })
    }

    /// 按当前 revision 的完整拓扑槽位查找对应持久身份。
    pub fn identity_for_slot(&self, slot: ExactTopologySlot) -> Option<&ExactPersistentSubshapeId> {
        self.entries.iter().find_map(|(id, candidate)| {
            matches!(candidate, ExactSubshapeLocator::TopologySlot(value) if *value == slot)
                .then_some(id)
        })
    }
}

const fn resolved_slot(shape: ExactResolvedSubshape) -> ExactTopologySlot {
    match shape {
        ExactResolvedSubshape::Vertex(id) => {
            ExactTopologySlot::new(crate::ExactSubshapeKind::Vertex, id.0)
        }
        ExactResolvedSubshape::Edge(id) => {
            ExactTopologySlot::new(crate::ExactSubshapeKind::Edge, id.0)
        }
        ExactResolvedSubshape::Face(id) => {
            ExactTopologySlot::new(crate::ExactSubshapeKind::Face, id.0)
        }
    }
}

fn topology_contains_slot(topology: &BRepTopology, slot: ExactTopologySlot) -> bool {
    match slot.kind {
        crate::ExactSubshapeKind::Vertex => slot.index < topology.vertices.len(),
        crate::ExactSubshapeKind::Edge => slot.index < topology.edges.len(),
        crate::ExactSubshapeKind::Loop => slot.index < topology.loops.len(),
        crate::ExactSubshapeKind::Face => slot.index < topology.faces.len(),
        crate::ExactSubshapeKind::Shell => slot.index < topology.shells.len(),
        crate::ExactSubshapeKind::Solid => slot.index < topology.solids.len(),
        crate::ExactSubshapeKind::Wire | crate::ExactSubshapeKind::Compound => false,
    }
}
