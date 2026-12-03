use crate::assembly::{ComponentId, ConfigurationId};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
/// 装配工艺序列的稳定标识。
pub struct AssemblySequenceId(pub u64);

impl AssemblySequenceId {
    /// 从持久化整数创建序列标识。
    pub const fn new(value: u64) -> Self { Self(value) }
    /// 返回序列标识的持久化整数。
    pub const fn raw(self) -> u64 { self.0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
/// 装配工序的稳定标识。
pub struct AssemblyStepId(pub u64);

impl AssemblyStepId {
    /// 从持久化整数创建工序标识。
    pub const fn new(value: u64) -> Self { Self(value) }
    /// 返回工序标识的持久化整数。
    pub const fn raw(self) -> u64 { self.0 }
}

/// 序列执行方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssemblySequenceDirection {
    /// 从零件到完整装配体。
    Assembly,
    /// 从装配体到分离零件。
    Disassembly,
    /// 面向维护和检修的服务流程。
    Service,
}

/// 可审计的装配工序类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssemblyStepKind {
    /// 插入组件。
    Insert,
    /// 移除组件。
    Remove,
    /// 紧固连接。
    Fasten,
    /// 松开紧固件。
    Unfasten,
    /// 连接多个组件。
    Join,
    /// 分离已连接组件。
    Separate,
    /// 调整组件或参数。
    Adjust,
    /// 检查装配状态。
    Inspect,
    /// 添加工艺标记。
    Mark,
    /// 用户定义工序。
    Custom,
}

impl AssemblyStepKind {
    /// 返回该工序类型是否必须指定目标组件。
    pub const fn requires_component(self) -> bool {
        !matches!(self, Self::Inspect | Self::Mark | Self::Custom)
    }
}

/// 单个装配工序。
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyStep {
    /// 工序稳定标识。
    pub id: AssemblyStepId,
    /// 工序名称。
    pub name: String,
    /// 工序操作类型。
    pub kind: AssemblyStepKind,
    /// 工序涉及的组件。
    pub component_ids: Vec<ComponentId>,
    /// 必须先完成的工序。
    pub predecessors: Vec<AssemblyStepId>,
    /// 所需工具名称。
    pub tools: Vec<String>,
    /// 可选工位名称。
    pub station: Option<String>,
    /// 预计持续时间，单位秒。
    pub estimated_duration_seconds: f64,
    /// 面向操作者的工序说明。
    pub instruction: String,
    /// 工序安全注意事项。
    pub safety_notes: Vec<String>,
    /// 工序适用的可选装配配置。
    pub configuration: Option<ConfigurationId>,
    /// 扩展工艺属性。
    pub properties: BTreeMap<String, String>,
}

impl AssemblyStep {
    /// 使用稳定标识、名称和类型创建空工序。
    pub fn new(id: AssemblyStepId, name: impl Into<String>, kind: AssemblyStepKind) -> Self {
        Self {
            id,
            name: name.into(),
            kind,
            component_ids: Vec::new(),
            predecessors: Vec::new(),
            tools: Vec::new(),
            station: None,
            estimated_duration_seconds: 0.0,
            instruction: String::new(),
            safety_notes: Vec::new(),
            configuration: None,
            properties: BTreeMap::new(),
        }
    }
}

/// 一个可持久化、可调度的装配工艺 DAG。
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblySequence {
    /// 序列稳定标识。
    pub id: AssemblySequenceId,
    /// 序列名称。
    pub name: String,
    /// 序列执行方向。
    pub direction: AssemblySequenceDirection,
    /// 序列包含的工序。
    pub steps: Vec<AssemblyStep>,
    /// 扩展序列属性。
    pub properties: BTreeMap<String, String>,
}

impl AssemblySequence {
    /// 使用稳定标识、名称和方向创建空序列。
    pub fn new(
        id: AssemblySequenceId,
        name: impl Into<String>,
        direction: AssemblySequenceDirection,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            direction,
            steps: Vec::new(),
            properties: BTreeMap::new(),
        }
    }

    /// 按稳定标识查询工序。
    pub fn step(&self, id: AssemblyStepId) -> Option<&AssemblyStep> {
        self.steps.iter().find(|step| step.id == id)
    }
}
