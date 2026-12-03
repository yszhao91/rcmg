//! BOM 稳定数据模型。

use crate::assembly::{ComponentId, ConfigurationId, PartFormat, PartId};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// BOM 的结构视图。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BOMStructure {
    /// 跨全部层级合并相同零件。
    Flat,
    /// 按父装配路径分别合并相同零件。
    Hierarchical,
    /// 仅列出物理零件，语义等同标准 CAD 的 Parts Only。
    PartsOnly,
    /// 只列出根装配体直接包含的组件。
    TopLevel,
}

/// BOM 生成选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BOMOptions {
    /// 输出结构。
    pub structure: BOMStructure,
    /// 指定配置；为空时使用活动配置。
    pub configuration: Option<ConfigurationId>,
    /// 是否包含被组件状态或配置抑制的实例。
    pub include_suppressed: bool,
    /// 是否包含参考组件。
    pub include_reference: bool,
}

impl Default for BOMOptions {
    fn default() -> Self {
        Self {
            structure: BOMStructure::PartsOnly,
            configuration: None,
            include_suppressed: false,
            include_reference: false,
        }
    }
}

/// BOM 行对应的零件来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BOMPartSource {
    /// 标准件或企业零件库目录项。
    Catalog {
        /// 跨文档稳定目录 ID。
        catalog_id: String,
    },
    /// 外部零件文件。
    External {
        /// 外部文件路径。
        path: String,
        /// 已识别文件格式。
        format: PartFormat,
    },
    /// 嵌入式原生零件。
    Internal,
    /// 参数化生成零件。
    Parametric {
        /// 参数化生成器稳定名称。
        generator: String,
    },
    /// 零件库引用缺失。
    Missing,
}

/// BOM 项目。
#[derive(Debug, Clone)]
pub struct BOMItem {
    /// 确定性项目编号。
    pub item_number: String,
    /// 零件定义标识。
    pub part_id: PartId,
    /// 工程零件号。
    pub part_number: String,
    /// 零件名称。
    pub part_name: String,
    /// 描述。
    pub description: Option<String>,
    /// 数量。
    pub quantity: usize,
    /// 材料。
    pub material: Option<String>,
    /// 单件质量；实例质量不一致或缺失时为空。
    pub unit_mass: Option<f32>,
    /// 总质量；任一实例质量缺失时为空。
    pub mass: Option<f32>,
    /// 被抑制实例数量。
    pub suppressed_quantity: usize,
    /// 参考实例数量。
    pub reference_quantity: usize,
    /// 实例组件标识。
    pub component_ids: Vec<ComponentId>,
    /// 从根装配到实例的稳定可读路径。
    pub instance_paths: Vec<String>,
    /// 层级 BOM 中的父装配路径。
    pub parent_path: Option<String>,
    /// 零件来源。
    pub source: BOMPartSource,
    /// 合并实例后的自定义属性列。
    pub custom_properties: BTreeMap<String, BOMPropertyRollup>,
}

/// 同一 BOM 行内自定义属性的汇总状态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BOMPropertyRollup {
    /// 所有实例均存在且值一致。
    Uniform(String),
    /// 所有实例均存在，但具有多个不同值。
    Mixed(Vec<String>),
    /// 部分实例缺失该属性；数组保存已有的不同值。
    PartiallyMissing(Vec<String>),
}

/// 一个已经递归物化、可由任意装配文档模型提供的 BOM occurrence。
#[derive(Debug, Clone)]
pub struct BOMOccurrence {
    /// 实例对应的组件标识。
    pub component_id: ComponentId,
    /// 实例引用的零件标识。
    pub part_id: PartId,
    /// 工程零件号。
    pub part_number: String,
    /// 零件名称。
    pub part_name: String,
    /// 零件描述。
    pub description: Option<String>,
    /// 零件材料。
    pub material: Option<String>,
    /// 单件质量。
    pub unit_mass: Option<f32>,
    /// 是否被抑制。
    pub suppressed: bool,
    /// 是否为参考实例。
    pub reference: bool,
    /// 从根装配到该实例的路径。
    pub instance_path: String,
    /// 该实例的父装配路径。
    pub parent_path: String,
    /// 根装配直接组件为 1。
    pub depth: usize,
    /// 零件来源。
    pub source: BOMPartSource,
    /// 实例自定义属性。
    pub custom_properties: BTreeMap<String, String>,
}

/// occurrence 聚合输入及其上游诊断。
#[derive(Debug, Clone, Default)]
pub struct BOMOccurrenceSet {
    /// 已递归物化的实例集合。
    pub occurrences: Vec<BOMOccurrence>,
    /// 物化时使用的配置。
    pub configuration: Option<ConfigurationId>,
    /// 上游物化过程产生的诊断。
    pub diagnostics: Vec<BOMDiagnostic>,
}

/// BOM 诊断类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BOMDiagnosticCode {
    /// 请求的配置不存在。
    MissingConfiguration,
    /// 树节点引用的组件记录不存在。
    MissingComponent,
    /// 组件引用的零件定义不存在。
    MissingPartReference,
    /// 组件记录未出现在装配树中。
    OrphanComponent,
}

/// BOM 生成诊断。
#[derive(Debug, Clone)]
pub struct BOMDiagnostic {
    /// 诊断代码。
    pub code: BOMDiagnosticCode,
    /// 相关组件。
    pub component_id: Option<ComponentId>,
    /// 人类可读说明。
    pub message: String,
}

/// 完整物料清单报告。
#[derive(Debug, Clone)]
pub struct BillOfMaterials {
    /// BOM 项目。
    pub items: Vec<BOMItem>,
    /// BOM 结构。
    pub structure: BOMStructure,
    /// 实际使用的配置。
    pub configuration: Option<ConfigurationId>,
    /// 参与报告的实例总数。
    pub instance_count: usize,
    /// 完整总质量；任一实例质量缺失时为空。
    pub total_mass: Option<f32>,
    /// 数据一致性诊断。
    pub diagnostics: Vec<BOMDiagnostic>,
}
