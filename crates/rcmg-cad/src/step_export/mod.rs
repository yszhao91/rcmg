//! 当前精确 B-Rep 到 ISO 10303-242 STEP 文本的无副作用导出。

mod audit;
mod bindings;
mod geometry;
mod pmi;
mod topology;
mod writer;

use alloc::string::{String, ToString};
use core::fmt::{Display, Formatter};

use rcmg_topo::BRepTopology;

pub use audit::{
    StepExportArtifact, StepExportCapability, StepExportCounts, StepExportDiagnostic,
    StepExportDiagnosticCode, StepExportDiagnosticSeverity, StepExportReport,
    StepPmiExportSummary, StepStructuralAudit, audit_step_text, export_step_brep_artifact,
    export_step_brep_with_pmi_artifact,
};
pub use bindings::{StepPmiTargetBinding, StepTopologyElement};
pub use topology::{export_step_brep, export_step_brep_with_pmi};

/// STEP 文件声明的长度单位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepLengthUnit { #[doc = "毫米。"] Millimeter, #[doc = "厘米。"] Centimeter, #[doc = "米。"] Meter, #[doc = "英寸。"] Inch, #[doc = "英尺。"] Foot }

/// STEP 精确导出参数。
#[derive(Debug, Clone)]
pub struct StepExportOptions {
    /// HEADER 中的文件名。
    pub file_name: String,
    /// 产品稳定标识。
    pub product_id: String,
    /// 产品显示名称。
    pub product_name: String,
    /// 所有几何数值使用的长度单位。
    pub length_unit: StepLengthUnit,
    /// 表示上下文中的模型精度。
    pub uncertainty: f32,
}

impl Default for StepExportOptions {
    fn default() -> Self {
        Self {
            file_name: "xor-export.step".to_string(),
            product_id: "xor-model".to_string(),
            product_name: "Xor CAD Model".to_string(),
            length_unit: StepLengthUnit::Millimeter,
            uncertainty: 1.0e-6,
        }
    }
}

/// STEP 精确导出失败。
#[derive(Debug, Clone)]
pub enum StepExportError {
    /// 参数或拓扑不满足导出契约。
    InvalidInput(String),
    /// 当前 STEP 精确域不能无损表达指定几何。
    UnsupportedGeometry(String),
    /// writer 生成的 Part 21 文本未通过结构审计。
    InvalidOutput(String),
}

impl Display for StepExportError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidInput(message) => write!(formatter, "STEP 导出输入无效: {message}"),
            Self::UnsupportedGeometry(message) => write!(formatter, "STEP 导出不支持: {message}"),
            Self::InvalidOutput(message) => write!(formatter, "STEP 导出结果无效: {message}"),
        }
    }
}

fn validate(topology: &BRepTopology, options: &StepExportOptions) -> Result<(), StepExportError> {
    if topology.solids.is_empty() { return Err(StepExportError::InvalidInput("模型没有实体".to_string())) }
    topology.validate().map_err(|error| StepExportError::InvalidInput(error.to_string()))?;
    if !options.uncertainty.is_finite() || options.uncertainty <= 0.0 {
        return Err(StepExportError::InvalidInput("uncertainty 必须是有限正数".to_string()));
    }
    if topology.solids.iter().any(|solid| !solid.inner_shells.is_empty()) {
        return Err(StepExportError::UnsupportedGeometry(
            "带内壳空腔的实体需要 BREP_WITH_VOIDS".to_string(),
        ));
    }
    Ok(())
}
