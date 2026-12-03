//! 配合与装配特征操作。

use alloc::vec::Vec;
use crate::assembly::{AssemblyError, AssemblyFeature, AssemblyResult, ComponentInstance,
    MateConstraint, MateId, MateLockTarget, MateReferenceState, MateType, StandardMate, TreePath};
use super::model::Assembly;

impl Assembly {
    /// 添加并验证配合约束。
    pub fn add_mate(&mut self, mut mate: MateConstraint) -> AssemblyResult<MateId> {
        for entity in &mate.entities {
            if !self.components.contains_key(&entity.component_id()) {
                return Err(AssemblyError::ComponentNotFound(entity.component_id()));
            }
        }
        if !mate.is_valid() { return Err(AssemblyError::Other("配合实体数量不满足类型契约".into())); }
        let reference_state = self.capture_mate_reference_state(&mate)?;
        let id = MateId::new(self.next_mate_id);
        self.next_mate_id += 1;
        mate.id = id;
        self.tree.add_mate_to_assembly(&TreePath::root(), id)
            .map_err(|error| AssemblyError::Other(alloc::format!("添加配合到树失败: {error:?}")))?;
        self.mates.insert(id, mate);
        self.mate_reference_states.insert(id, reference_state);
        Ok(id)
    }
    /// 反序列化时按稳定标识恢复配合。
    pub(crate) fn restore_mate_record(&mut self, mate: MateConstraint) -> AssemblyResult<()> {
        if self.mates.contains_key(&mate.id) { return Err(AssemblyError::Other("配合标识重复".into())); }
        for entity in &mate.entities {
            if !self.components.contains_key(&entity.component_id()) {
                return Err(AssemblyError::ComponentNotFound(entity.component_id()));
            }
        }
        if !mate.is_valid() { return Err(AssemblyError::Other("配合实体数量不满足类型契约".into())); }
        let id = mate.id;
        let reference_state = self.capture_mate_reference_state(&mate)?;
        self.mates.insert(id, mate);
        self.mate_reference_states.insert(id, reference_state);
        self.next_mate_id = self.next_mate_id.max(id.raw().saturating_add(1));
        Ok(())
    }
    /// 查询配合。
    pub fn get_mate(&self, id: MateId) -> Option<&MateConstraint> { self.mates.get(&id) }
    /// 移除配合。
    pub fn remove_mate(&mut self, id: MateId) -> AssemblyResult<MateConstraint> {
        let removed = self.mates.remove(&id).ok_or(AssemblyError::MateNotFound(id))?;
        self.mate_reference_states.remove(&id);
        Ok(removed)
    }
    /// 设置锁定或固定配合的目标相对坐标架。
    pub fn set_mate_lock_target(
        &mut self,
        id: MateId,
        target: MateLockTarget,
    ) -> AssemblyResult<()> {
        let mate = self.mates.get(&id).ok_or(AssemblyError::MateNotFound(id))?;
        if !matches!(&mate.mate_type,
            MateType::Standard(StandardMate::Lock | StandardMate::Fixed))
        {
            return Err(AssemblyError::Other("只有锁定或固定配合可以设置目标坐标架".into()));
        }
        let mut state = self.mate_reference_states.get(&id).copied().unwrap_or_default();
        state.relative_frame = Some(target.relative);
        self.mate_reference_states.insert(id, state);
        Ok(())
    }
    /// 查询锁定配合的目标相对坐标架。
    pub fn get_mate_lock_target(&self, id: MateId) -> Option<MateLockTarget> {
        self.mate_reference_states.get(&id)
            .and_then(|state| state.relative_frame)
            .map(MateLockTarget::new)
    }
    /// 原子替换配合的统一参考状态。
    pub fn set_mate_reference_state(
        &mut self,
        id: MateId,
        state: MateReferenceState,
    ) -> AssemblyResult<()> {
        if !self.mates.contains_key(&id) {
            return Err(AssemblyError::MateNotFound(id));
        }
        if !state.is_valid() {
            return Err(AssemblyError::Other(
                "配合参考状态必须包含有限相位和单位正交右手坐标架".into(),
            ));
        }
        self.mate_reference_states.insert(id, state);
        Ok(())
    }
    /// 查询配合的统一参考状态。
    pub fn get_mate_reference_state(&self, id: MateId) -> Option<MateReferenceState> {
        self.mate_reference_states.get(&id).copied()
    }
    /// 以当前组件位姿重新捕获配合零点，用于重新定相或接受当前位置。
    pub fn recapture_mate_reference_state(
        &mut self,
        id: MateId,
    ) -> AssemblyResult<MateReferenceState> {
        let mate = self.mates.get(&id)
            .cloned()
            .ok_or(AssemblyError::MateNotFound(id))?;
        let state = self.capture_mate_reference_state(&mate)?;
        self.mate_reference_states.insert(id, state);
        Ok(state)
    }
    fn capture_mate_reference_state(
        &self,
        mate: &MateConstraint,
    ) -> AssemblyResult<MateReferenceState> {
        let frames = mate.entities.iter().map(|entity| {
            self.components.get(&entity.component_id())
                .map(|component| component.transform)
                .ok_or(AssemblyError::ComponentNotFound(entity.component_id()))
        }).collect::<AssemblyResult<Vec<_>>>()?;
        MateReferenceState::capture(mate, &frames)
            .map_err(|error| AssemblyError::Other(error.to_string()))
    }
    /// 返回全部配合。
    pub fn get_all_mates(&self) -> Vec<&MateConstraint> { self.mates.values().collect() }
    /// 返回全部组件。
    pub fn get_all_components(&self) -> Vec<&ComponentInstance> { self.components.values().collect() }
    /// 添加装配特征。
    pub fn add_feature(&mut self, feature: AssemblyFeature) { self.features.push(feature); }
}
