//! 装配工艺序列的稳定序列化模型。

use alloc::{collections::BTreeMap, string::String, vec::Vec};
use serde::{Deserialize, Serialize};

/// 装配或拆卸工艺序列的持久化结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblySequenceSchema {
    /// 序列的稳定标识符。
    pub id: String,
    /// 序列的显示名称。
    pub name: String,
    /// 工艺方向，例如装配或拆卸。
    pub direction: String,
    #[serde(default)]
    /// 按依赖关系组织的工艺步骤。
    pub steps: Vec<AssemblyStepSchema>,
    #[serde(default)]
    /// 序列级扩展属性。
    pub properties: BTreeMap<String, String>,
}

/// 单个装配或拆卸工艺步骤的持久化结构。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyStepSchema {
    /// 步骤的稳定标识符。
    pub id: String,
    /// 步骤的显示名称。
    pub name: String,
    /// 步骤的工艺类型。
    pub kind: String,
    #[serde(default)]
    /// 此步骤涉及的组件标识符。
    pub component_ids: Vec<String>,
    #[serde(default)]
    /// 必须先完成的步骤标识符。
    pub predecessors: Vec<String>,
    #[serde(default)]
    /// 执行步骤所需的工具名称。
    pub tools: Vec<String>,
    #[serde(default)]
    /// 执行步骤的可选工位。
    pub station: Option<String>,
    #[serde(default)]
    /// 预计执行时长，单位为秒。
    pub estimated_duration_seconds: f64,
    #[serde(default)]
    /// 面向操作者的工艺说明。
    pub instruction: String,
    #[serde(default)]
    /// 执行步骤时必须遵守的安全事项。
    pub safety_notes: Vec<String>,
    #[serde(default)]
    /// 执行步骤所需的可选装配配置。
    pub configuration: Option<String>,
    #[serde(default)]
    /// 步骤级扩展属性。
    pub properties: BTreeMap<String, String>,
}
