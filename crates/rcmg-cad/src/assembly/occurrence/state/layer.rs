use alloc::collections::BTreeMap;

use crate::assembly::component::ComponentId;

use super::{OccurrenceOverride, OccurrenceStateKey};
use super::super::OccurrencePath;

/// 一个职责单一、可替换的 occurrence 覆写层。
#[derive(Debug, Clone, Default)]
pub struct OccurrenceOverrideLayer {
    overrides: BTreeMap<OccurrenceStateKey, OccurrenceOverride>,
}

impl OccurrenceOverrideLayer {
    /// 创建空覆写层。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置完整覆写值并返回旧值。
    pub fn set(
        &mut self,
        occurrence_id: ComponentId,
        value: OccurrenceOverride,
    ) -> Option<OccurrenceOverride> {
        self.overrides.insert(OccurrenceStateKey::Definition(occurrence_id), value)
    }

    /// 清除 occurrence 在本层的全部覆写。
    pub fn clear(&mut self, occurrence_id: ComponentId) -> Option<OccurrenceOverride> {
        self.overrides.remove(&OccurrenceStateKey::Definition(occurrence_id))
    }

    /// 查询 occurrence 在本层的覆写。
    pub fn get(&self, occurrence_id: ComponentId) -> Option<&OccurrenceOverride> {
        self.overrides.get(&OccurrenceStateKey::Definition(occurrence_id))
    }

    /// 设置具体展开路径的覆写并返回旧值。
    pub fn set_path(
        &mut self,
        path: OccurrencePath,
        value: OccurrenceOverride,
    ) -> Option<OccurrenceOverride> {
        self.overrides.insert(OccurrenceStateKey::Path(path), value)
    }

    /// 清除具体展开路径的覆写。
    pub fn clear_path(&mut self, path: &OccurrencePath) -> Option<OccurrenceOverride> {
        self.overrides.remove(&OccurrenceStateKey::Path(path.clone()))
    }

    /// 查询具体展开路径的覆写。
    pub fn get_path(&self, path: &OccurrencePath) -> Option<&OccurrenceOverride> {
        self.overrides.get(&OccurrenceStateKey::Path(path.clone()))
    }

    /// 返回覆写数量。
    pub fn len(&self) -> usize {
        self.overrides.len()
    }

    /// 判断覆写层是否为空。
    pub fn is_empty(&self) -> bool {
        self.overrides.is_empty()
    }

    /// 按稳定 ID 顺序遍历覆写。
    pub fn iter(&self) -> impl Iterator<Item = (&OccurrenceStateKey, &OccurrenceOverride)> {
        self.overrides.iter()
    }

    pub(super) fn entry_mut(&mut self, occurrence_id: ComponentId) -> &mut OccurrenceOverride {
        self.overrides.entry(OccurrenceStateKey::Definition(occurrence_id)).or_default()
    }
}
