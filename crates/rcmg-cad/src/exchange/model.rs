//! 精确交换格式的协议无关公共契约。

use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
    vec::Vec,
};
use core::fmt;
use rcmg_topo::{BRepTopology, EdgeId, FaceId, ShellId, VertexId};

/// 当前支持的精确交换格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExactExchangeFormat {
    /// ISO 10303 STEP。
    Step,
    /// Initial Graphics Exchange Specification。
    Iges,
}

impl ExactExchangeFormat {
    /// 人类可读标准名称。
    pub const fn name(self) -> &'static str {
        match self { Self::Step => "STEP", Self::Iges => "IGES" }
    }

    /// 标准文件扩展名集合。
    pub const fn extensions(self) -> &'static [&'static str] {
        match self { Self::Step => &["step", "stp"], Self::Iges => &["iges", "igs"] }
    }

    /// 从扩展名识别精确格式。
    pub fn from_extension(extension: &str) -> Option<Self> {
        let extension = extension.trim().trim_start_matches('.');
        [Self::Step, Self::Iges].into_iter()
            .find(|format| format.extensions().iter().any(|item| extension.eq_ignore_ascii_case(item)))
    }
}

/// 交换处理阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactExchangeStage {
    /// 内容签名与格式识别。
    Detection,
    /// 协议词法、目录和实体参数解析。
    Parse,
    /// 精确曲线、曲面和 B-Rep 拓扑构造。
    Topology,
    /// 模型空间单位缩放。
    Scale,
    /// 输入大小或实体数量限制。
    ResourceLimit,
}

/// 精确交换失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactExchangeError {
    /// 已知格式，探测失败时为空。
    pub format: Option<ExactExchangeFormat>,
    /// 失败阶段。
    pub stage: ExactExchangeStage,
    /// 可展示诊断。
    pub message: String,
}

impl ExactExchangeError {
    pub(crate) fn new(
        format: Option<ExactExchangeFormat>, stage: ExactExchangeStage, message: impl Into<String>,
    ) -> Self { Self { format, stage, message: message.into() } }
}

impl fmt::Display for ExactExchangeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(format) = self.format {
            write!(formatter, "{} {:?} 失败：{}", format.name(), self.stage, self.message)
        } else { write!(formatter, "交换格式 {:?} 失败：{}", self.stage, self.message) }
    }
}

impl std::error::Error for ExactExchangeError {}

/// 精确交换导入资源与缩放选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactImportOptions {
    /// 显式格式；为空时根据内容探测。
    pub format: Option<ExactExchangeFormat>,
    /// 导入后应用到模型空间的统一比例。
    pub unit_scale: f32,
    /// 最大文本字节数。
    pub maximum_input_bytes: usize,
    /// 最大协议实体数量。
    pub maximum_entities: usize,
}

impl Default for ExactImportOptions {
    fn default() -> Self {
        Self { format: None, unit_scale: 1.0, maximum_input_bytes: 256 * 1024 * 1024,
            maximum_entities: 2_000_000 }
    }
}

/// 协议中声明的长度单位。
#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddedLengthUnit {
    /// 标准单位名称。
    pub name: String,
    /// 一个模型单位对应的米数。
    pub meters_per_model_unit: f64,
}

/// 跨 STEP/IGES 稳定来源键。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExactSourceRef {
    /// STEP 实体编号。
    StepEntity(i32),
    /// IGES Directory Entry 编号。
    IgesEntity(i32),
    /// IGES 列表实体中的 1-based 子元素。
    IgesSubentity {
        /// IGES 目录项实体类型号。
        entity: i32,
        /// 子实体在父实体引用序列中的索引。
        index: usize,
    },
}

impl ExactSourceRef {
    /// 生成包含元素类别的确定性稳定名称。
    pub fn stable_name(self, source_name: &str, category: &str) -> String {
        match self {
            Self::StepEntity(entity) => format!("step/{source_name}/{category}/#{entity}"),
            Self::IgesEntity(entity) => format!("iges/{source_name}/{category}/D{entity}"),
            Self::IgesSubentity { entity, index } => {
                format!("iges/{source_name}/{category}/D{entity}[{index}]")
            }
        }
    }
}

/// 协议来源到精确拓扑 ID 的统一映射。
#[derive(Debug, Clone, Default)]
pub struct ExactExchangeProvenance {
    /// 来源顶点到精确拓扑顶点。
    pub vertices: BTreeMap<ExactSourceRef, VertexId>,
    /// 来源边到精确拓扑边。
    pub edges: BTreeMap<ExactSourceRef, EdgeId>,
    /// 来源面到精确拓扑面。
    pub faces: BTreeMap<ExactSourceRef, FaceId>,
    /// 来源壳到精确拓扑壳。
    pub shells: BTreeMap<ExactSourceRef, ShellId>,
    /// 来源实体到精确拓扑实体索引。
    pub solids: BTreeMap<ExactSourceRef, usize>,
}

/// 交换结果的几何表示语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExchangeRepresentationKind {
    /// 可继续精确建模的边界表示。
    ExactBrep,
    /// 保留参数曲线的二维交换文档。
    PlanarParametric,
    /// 由精确模型离散得到的近似网格。
    DerivedMesh,
    /// 从外部文件导入且不伪装成精确实体的网格。
    ImportedMesh,
}

/// 单个交换对象相对来源协议的保真度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExchangeFidelity {
    /// 来源参数和拓扑语义被精确保留。
    Exact,
    /// 使用可逆或有界的单位、坐标或协议表示转换。
    Converted,
    /// 使用显式误差界的近似表示。
    Approximated,
    /// 来源语义无法表示并被明确丢弃。
    Dropped,
}

/// 来源对象的名称、层和保真度记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactExchangeObjectMetadata {
    /// 协议对象原始名称。
    pub name: Option<String>,
    /// 协议对象原始层或 IGES level。
    pub layer: Option<String>,
    /// 相对来源对象的保真度。
    pub fidelity: ExchangeFidelity,
}

/// 跨 STEP/IGES 的协议无关文档元数据。
#[derive(Debug, Clone)]
pub struct ExactExchangeMetadata {
    /// 导入后的权威表示类型。
    pub representation: ExchangeRepresentationKind,
    /// 来源文档或产品名称。
    pub document_name: Option<String>,
    /// 文件中实际映射到导入对象的层集合。
    pub layers: BTreeSet<String>,
    /// 稳定来源键到原始对象元数据的映射。
    pub objects: BTreeMap<ExactSourceRef, ExactExchangeObjectMetadata>,
}

/// 导入拓扑统计。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactImportStats {
    /// 顶点数量。
    pub vertices: usize,
    /// 边数量。
    pub edges: usize,
    /// 面数量。
    pub faces: usize,
    /// 壳数量。
    pub shells: usize,
    /// 实体数量。
    pub solids: usize,
}

/// 非致命诊断等级。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactExchangeSeverity {
    /// 正常处理信息。
    Information,
    /// 不阻止导入但需要用户关注的问题。
    Warning,
}

/// 非致命交换诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactExchangeDiagnostic {
    /// 诊断等级。
    pub severity: ExactExchangeSeverity,
    /// 稳定机器可读代码。
    pub code: &'static str,
    /// 本地化可展示信息。
    pub message: String,
}

/// 统一精确导入结果。
#[derive(Debug, Clone)]
pub struct ExactImportResult {
    /// 实际使用的交换格式。
    pub format: ExactExchangeFormat,
    /// 权威精确拓扑。
    pub topology: BRepTopology,
    /// 协议来源到拓扑 ID 的映射。
    pub provenance: ExactExchangeProvenance,
    /// 名称、层和表示保真度。
    pub metadata: ExactExchangeMetadata,
    /// 拓扑元素统计。
    pub stats: ExactImportStats,
    /// 解析得到的协议实体数量。
    pub source_entity_count: usize,
    /// 文件内嵌长度单位。
    pub embedded_unit: Option<EmbeddedLengthUnit>,
    /// 非致命导入诊断。
    pub diagnostics: Vec<ExactExchangeDiagnostic>,
}
