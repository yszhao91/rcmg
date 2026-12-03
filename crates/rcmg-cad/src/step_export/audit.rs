//! AP242 导出产物、能力清单与 Part 21 结构审计。

use alloc::{format, string::String, vec, vec::Vec};

use rcmg_topo::BRepTopology;
use serde::{Deserialize, Serialize};

use crate::exchange::{
    Ap242ApplicationProtocol, Ap242PmiMode, Ap242PmiPackage, Ap242ShapeAspectRole,
};

use super::{
    StepExportError, StepExportOptions, StepPmiTargetBinding,
    topology::{export_step_brep, export_step_brep_with_pmi},
};

const AP242_SCHEMA: &str = "AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF";

/// 成功产物实际承诺的交换能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepExportCapability {
    #[doc = "导出精确边界表示拓扑与几何。"] ExactBrep,
    #[doc = "导出产品定义及其形状表示关系。"] ProductStructure,
    #[doc = "导出长度单位和模型不确定度。"] UnitsAndUncertainty,
    #[doc = "导出可机读的语义 PMI。"] SemanticPmi,
    #[doc = "导出 PMI 图形表示。"] GraphicPmi,
    #[doc = "导出与 PMI 关联的保存视图。"] SavedViews,
    #[doc = "保留 PMI 与目标几何之间的交叉高亮关系。"] CrossHighlighting,
    #[doc = "导出用于交换验收的验证属性。"] ValidationProperties,
    #[doc = "导出受影响几何的测量属性。"] AffectedGeometryMeasures,
}

/// 生产交换诊断严重级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepExportDiagnosticSeverity {
    #[doc = "不影响交换承诺的信息提示。"] Information,
    #[doc = "需要调用方关注的非致命风险。"] Warning,
}

/// 稳定、可供 CLI 和 AI 判断的交换诊断代码。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepExportDiagnosticCode {
    #[doc = "一般交换信息。"] Informational,
    #[doc = "接收端兼容性可能存在风险。"] InteroperabilityRisk,
}

/// 非致命生产交换诊断；致命问题通过 `StepExportError` 返回。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepExportDiagnostic {
    #[doc = "诊断严重级别。"] pub severity: StepExportDiagnosticSeverity,
    #[doc = "供程序稳定判断的诊断代码。"] pub code: StepExportDiagnosticCode,
    #[doc = "诊断关联的源对象标识；全局诊断时为空。"] pub item_id: Option<String>,
    #[doc = "面向用户的诊断说明。"] pub message: String,
}

/// 导出对象数量，用于交换审计和流水线统计。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepExportCounts {
    #[doc = "导出拓扑中的顶点数量。"] pub vertices: usize,
    #[doc = "导出拓扑中的边数量。"] pub edges: usize,
    #[doc = "导出拓扑中的面数量。"] pub faces: usize,
    #[doc = "导出拓扑中的实体数量。"] pub solids: usize,
    #[doc = "导出的 PMI 项数量。"] pub pmi_items: usize,
    #[doc = "导出的保存视图数量。"] pub saved_views: usize,
    #[doc = "PMI 目标到拓扑元素的显式绑定数量。"] pub target_bindings: usize,
}

/// PMI 交换级别快照。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepPmiExportSummary {
    #[doc = "实际使用的 AP242 应用协议版本。"] pub protocol: Ap242ApplicationProtocol,
    #[doc = "实际使用的 PMI 表达模式。"] pub mode: Ap242PmiMode,
}

/// 对真实 Part 21 文本执行的结构审计结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepStructuralAudit {
    #[doc = "Part 21 DATA 段中的实体数量。"] pub entity_count: usize,
    #[doc = "DATA 实体之间经过校验的引用总数。"] pub reference_count: usize,
}

/// 一次成功 AP242 导出的机器可读报告。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepExportReport {
    #[doc = "Part 21 文件声明的 EXPRESS schema。"] pub schema: String,
    #[doc = "导出是否完整满足请求且未降级。"] pub lossless: bool,
    #[doc = "导出对象的分类数量。"] pub counts: StepExportCounts,
    #[doc = "本次 PMI 导出的协议与模式；未导出 PMI 时为空。"] pub pmi: Option<StepPmiExportSummary>,
    #[doc = "产物实际具备的交换能力。"] pub capabilities: Vec<StepExportCapability>,
    #[doc = "对最终 Part 21 文本执行的结构审计结果。"] pub structural_audit: StepStructuralAudit,
    #[doc = "导出过程中产生的非致命诊断。"] pub diagnostics: Vec<StepExportDiagnostic>,
}

/// STEP 文本及其生产验收证据。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepExportArtifact {
    #[doc = "完整 ISO 10303-21 文本。"] pub text: String,
    #[doc = "与该文本对应的能力和验收报告。"] pub report: StepExportReport,
}

/// 导出精确 B-Rep，并对真实 Part 21 文本执行结构验收。
pub fn export_step_brep_artifact(
    topology: &BRepTopology,
    options: &StepExportOptions,
) -> Result<StepExportArtifact, StepExportError> {
    let text = export_step_brep(topology, options)?;
    artifact(text, topology, None, 0)
}

/// 导出 AP242 B-Rep 与 PMI，并返回可序列化能力清单和结构验收结果。
pub fn export_step_brep_with_pmi_artifact(
    topology: &BRepTopology,
    options: &StepExportOptions,
    package: &Ap242PmiPackage,
    bindings: &[StepPmiTargetBinding],
) -> Result<StepExportArtifact, StepExportError> {
    let text = export_step_brep_with_pmi(topology, options, package, bindings)?;
    artifact(text, topology, Some(package), bindings.len())
}

fn artifact(
    text: String,
    topology: &BRepTopology,
    package: Option<&Ap242PmiPackage>,
    binding_count: usize,
) -> Result<StepExportArtifact, StepExportError> {
    let structural_audit = audit_step_text(&text)?;
    let pmi = package.map(|value| StepPmiExportSummary {
        protocol: value.protocol,
        mode: value.mode,
    });
    let counts = StepExportCounts {
        vertices: topology.vertices.len(),
        edges: topology.edges.len(),
        faces: topology.faces.len(),
        solids: topology.solids.len(),
        pmi_items: package.map_or(0, |value| value.items.len()),
        saved_views: package.map_or(0, |value| value.saved_views.len()),
        target_bindings: binding_count,
    };
    Ok(StepExportArtifact {
        text,
        report: StepExportReport {
            schema: String::from(AP242_SCHEMA),
            lossless: true,
            counts,
            pmi,
            capabilities: capabilities(package),
            structural_audit,
            diagnostics: Vec::new(),
        },
    })
}

fn capabilities(package: Option<&Ap242PmiPackage>) -> Vec<StepExportCapability> {
    let mut result = vec![
        StepExportCapability::ExactBrep,
        StepExportCapability::ProductStructure,
        StepExportCapability::UnitsAndUncertainty,
    ];
    let Some(package) = package else { return result };
    if !package.items.is_empty() {
        result.push(StepExportCapability::SemanticPmi);
    }
    if package.mode == Ap242PmiMode::SemanticAndPresentation {
        result.extend([
            StepExportCapability::GraphicPmi,
            StepExportCapability::CrossHighlighting,
            StepExportCapability::ValidationProperties,
        ]);
        if !package.saved_views.is_empty() {
            result.push(StepExportCapability::SavedViews);
        }
        if package.items.iter().flat_map(|item| &item.targets).any(|target| {
            matches!(target.role, Ap242ShapeAspectRole::Edge
                | Ap242ShapeAspectRole::Face | Ap242ShapeAspectRole::Solid)
        }) {
            result.push(StepExportCapability::AffectedGeometryMeasures);
        }
    }
    result
}

/// 校验 Part 21 包络、AP242 schema、实体编号和全部实体引用范围。
pub fn audit_step_text(text: &str) -> Result<StepStructuralAudit, StepExportError> {
    if !text.starts_with("ISO-10303-21;\nHEADER;\n")
        || !text.ends_with("ENDSEC;\nEND-ISO-10303-21;\n")
        || !text.contains(&format!("FILE_SCHEMA(('{AP242_SCHEMA}'));"))
    {
        return Err(invalid("Part 21 包络或 AP242 schema 声明无效"));
    }
    let mut in_data = false;
    let mut data_closed = false;
    let mut entities = Vec::new();
    for line in text.lines() {
        if line == "DATA;" {
            if in_data || data_closed { return Err(invalid("DATA 段重复")) }
            in_data = true;
            continue;
        }
        if in_data && line == "ENDSEC;" {
            in_data = false;
            data_closed = true;
            continue;
        }
        if in_data {
            let (id, body) = parse_entity(line)?;
            if id != entities.len() + 1 {
                return Err(invalid("STEP 实体编号不连续"));
            }
            entities.push(body);
        }
    }
    if !data_closed || entities.is_empty() {
        return Err(invalid("DATA 段未闭合或没有实体"));
    }
    let mut reference_count = 0;
    for body in &entities {
        for reference in entity_references(body) {
            reference_count += 1;
            if reference == 0 || reference > entities.len() {
                return Err(invalid("STEP 实体包含越界引用"));
            }
        }
    }
    Ok(StepStructuralAudit { entity_count: entities.len(), reference_count })
}

fn parse_entity(line: &str) -> Result<(usize, &str), StepExportError> {
    let (head, body) = line.split_once('=').ok_or_else(|| invalid("DATA 行缺少等号"))?;
    let id = head.strip_prefix('#').and_then(|value| value.parse().ok())
        .ok_or_else(|| invalid("DATA 行实体编号无效"))?;
    let body = body.strip_suffix(';').ok_or_else(|| invalid("DATA 行缺少分号"))?;
    if body.is_empty() { return Err(invalid("STEP 实体内容为空")) }
    Ok((id, body))
}

fn entity_references(body: &str) -> Vec<usize> {
    let bytes = body.as_bytes();
    let mut result = Vec::new();
    let mut index = 0;
    let mut quoted = false;
    while index < bytes.len() {
        if bytes[index] == b'\'' {
            if quoted && bytes.get(index + 1) == Some(&b'\'') { index += 2; continue }
            quoted = !quoted;
        } else if !quoted && bytes[index] == b'#' {
            let start = index + 1;
            index = start;
            while index < bytes.len() && bytes[index].is_ascii_digit() { index += 1 }
            if start < index {
                if let Ok(value) = body[start..index].parse() { result.push(value) }
                continue;
            }
        }
        index += 1;
    }
    result
}

fn invalid(message: &str) -> StepExportError {
    StepExportError::InvalidOutput(String::from(message))
}
