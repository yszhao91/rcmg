//! PMI 稳定标识到 STEP 语义定义实体的目录。

use alloc::{collections::BTreeMap, string::String, vec::Vec};

/// 隔离原生语义 writer 与图形呈现 writer 的实体引用边界。
#[derive(Debug, Default)]
pub(super) struct PmiSemanticEntityCatalog {
    definitions: BTreeMap<String, Vec<i32>>,
    targets: BTreeMap<String, Vec<i32>>,
}

impl PmiSemanticEntityCatalog {
    /// 记录所有 PMI 均具备的结构化属性回退定义。
    pub(super) fn record_fallback(&mut self, id: &str, definitions: Vec<i32>) {
        debug_assert!(!definitions.is_empty(), "PMI 回退定义不能为空");
        let previous = self.definitions.insert(id.into(), definitions);
        debug_assert!(previous.is_none(), "PMI 稳定标识必须唯一");
    }

    /// 原生 AP242 定义可用时替换结构化属性回退。
    pub(super) fn replace_with_native(&mut self, id: &str, definitions: Vec<i32>) {
        debug_assert!(!definitions.is_empty(), "PMI 原生定义不能为空");
        let previous = self.definitions.insert(id.into(), definitions);
        debug_assert!(previous.is_some(), "原生 PMI 必须已有回退定义");
    }

    /// 已登记的稳定 PMI 数量。
    pub(super) fn len(&self) -> usize {
        self.definitions.len()
    }

    /// 返回指定 PMI 的原生定义或结构化回退定义。
    pub(super) fn definitions(&self, id: &str) -> Option<&[i32]> {
        self.definitions.get(id).map(Vec::as_slice)
    }

    /// 记录 PMI 指向的 shape aspect，用于呈现交叉高亮。
    pub(super) fn record_targets(&mut self, id: &str, targets: Vec<i32>) {
        let previous = self.targets.insert(id.into(), targets);
        debug_assert!(previous.is_none(), "PMI 目标只能登记一次");
    }

    /// 返回指定 PMI 的全部 shape aspect。
    pub(super) fn targets(&self, id: &str) -> Option<&[i32]> {
        self.targets.get(id).map(Vec::as_slice)
    }
}
