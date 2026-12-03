//! STEP/IGES 到统一精确拓扑的受限导入流水线。

use alloc::{format, string::ToString, vec, vec::Vec};

use super::detect::detect_exact_format;
use super::metadata;
use super::model::{
    EmbeddedLengthUnit, ExactExchangeDiagnostic, ExactExchangeError, ExactExchangeFormat,
    ExactExchangeMetadata, ExactExchangeSeverity, ExactExchangeStage, ExactImportOptions,
    ExactImportResult, ExactImportStats,
};
use super::provenance;
use crate::{exact_uniform_scale::scale_brep_uniform, iges::IgesFile, step::StepFile};

/// 在统一资源、错误和来源映射契约下导入 STEP 或 IGES 精确 B-Rep。
pub fn import_exact(
    content: &str, options: ExactImportOptions,
) -> Result<ExactImportResult, ExactExchangeError> {
    if content.len() > options.maximum_input_bytes {
        return Err(ExactExchangeError::new(options.format, ExactExchangeStage::ResourceLimit,
            format!("输入大小 {} 超过限制 {}", content.len(), options.maximum_input_bytes)));
    }
    if !options.unit_scale.is_finite() || options.unit_scale <= 0.0 {
        return Err(ExactExchangeError::new(options.format, ExactExchangeStage::Scale,
            "单位比例必须是有限正数"));
    }
    let format = options.format.map_or_else(|| detect_exact_format(content), Ok)?;
    let mut result = match format {
        ExactExchangeFormat::Step => import_step(content, options.maximum_entities)?,
        ExactExchangeFormat::Iges => import_iges(content, options.maximum_entities)?,
    };
    if options.unit_scale != 1.0 { result = result.scaled(options.unit_scale)?; }
    Ok(result)
}

impl ExactImportResult {
    /// 在保持拓扑 ID 与来源映射的前提下应用统一比例。
    pub fn scaled(mut self, factor: f32) -> Result<Self, ExactExchangeError> {
        if !factor.is_finite() || factor <= 0.0 {
            return Err(ExactExchangeError::new(Some(self.format), ExactExchangeStage::Scale,
                "单位比例必须是有限正数"));
        }
        self.topology = scale_brep_uniform(&self.topology, factor).map_err(|error| {
            ExactExchangeError::new(Some(self.format), ExactExchangeStage::Scale, error.to_string())
        })?;
        self.diagnostics.push(ExactExchangeDiagnostic {
            severity: ExactExchangeSeverity::Information,
            code: "exchange.unit_scale_applied",
            message: format!("已应用统一长度比例 {factor}"),
        });
        Ok(self)
    }
}

fn import_step(content: &str, maximum_entities: usize) -> Result<ExactImportResult, ExactExchangeError> {
    let format = ExactExchangeFormat::Step;
    let file = StepFile::parse(content).map_err(|error| {
        ExactExchangeError::new(Some(format), ExactExchangeStage::Parse, error.to_string())
    })?;
    enforce_entity_limit(format, file.source_entity_count(), maximum_entities)?;
    let count = file.source_entity_count();
    let embedded_unit = file.embedded_length_unit().map(|(name, meters)| EmbeddedLengthUnit {
        name: name.to_string(),
        meters_per_model_unit: meters,
    });
    let imported = file.parse_brep_with_provenance().map_err(|error| {
        ExactExchangeError::new(Some(format), ExactExchangeStage::Topology, error.to_string())
    })?;
    let provenance = provenance::step(imported.provenance);
    let metadata = metadata::step(&file, &provenance);
    let topology = imported.topology;
    let diagnostics = embedded_unit.as_ref().map_or_else(|| vec![ExactExchangeDiagnostic {
        severity: ExactExchangeSeverity::Warning,
        code: "exchange.embedded_unit_missing",
        message: "STEP 几何上下文未提供可识别长度单位".to_string(),
    }], |unit| vec![ExactExchangeDiagnostic {
        severity: ExactExchangeSeverity::Information,
        code: "exchange.embedded_unit_detected",
        message: format!("识别到 STEP 长度单位 {}", unit.name),
    }]);
    Ok(result(format, topology, provenance, metadata, count, embedded_unit, diagnostics))
}

fn import_iges(content: &str, maximum_entities: usize) -> Result<ExactImportResult, ExactExchangeError> {
    let format = ExactExchangeFormat::Iges;
    let file = IgesFile::parse(content).map_err(|error| {
        ExactExchangeError::new(Some(format), ExactExchangeStage::Parse, error.to_string())
    })?;
    enforce_entity_limit(format, file.entities().len(), maximum_entities)?;
    let count = file.entities().len();
    let embedded_unit = file.global().length_unit.as_ref().and_then(|unit| {
        file.global().meters_per_model_unit().map(|meters| EmbeddedLengthUnit {
            name: unit.name().to_string(), meters_per_model_unit: meters,
        })
    });
    let imported = file.parse_brep_with_provenance().map_err(|error| {
        ExactExchangeError::new(Some(format), ExactExchangeStage::Topology, error.to_string())
    })?;
    let provenance = provenance::iges(imported.provenance);
    let metadata = metadata::iges(&file, &provenance);
    let topology = imported.topology;
    let diagnostics = embedded_unit.as_ref().map_or_else(|| vec![ExactExchangeDiagnostic {
        severity: ExactExchangeSeverity::Warning,
        code: "exchange.embedded_unit_missing",
        message: "IGES Global Section 未提供可用长度单位".to_string(),
    }], |unit| vec![ExactExchangeDiagnostic {
        severity: ExactExchangeSeverity::Information,
        code: "exchange.embedded_unit_detected",
        message: format!("识别到 IGES 长度单位 {}", unit.name),
    }]);
    Ok(result(format, topology, provenance, metadata, count, embedded_unit, diagnostics))
}

fn enforce_entity_limit(
    format: ExactExchangeFormat, actual: usize, maximum: usize,
) -> Result<(), ExactExchangeError> {
    if maximum == 0 || actual > maximum {
        return Err(ExactExchangeError::new(Some(format), ExactExchangeStage::ResourceLimit,
            format!("协议实体数量 {actual} 超过限制 {maximum}")));
    }
    Ok(())
}

fn result(
    format: ExactExchangeFormat, topology: rcmg_topo::BRepTopology,
    provenance: super::model::ExactExchangeProvenance, metadata: ExactExchangeMetadata,
    source_entity_count: usize,
    embedded_unit: Option<EmbeddedLengthUnit>, diagnostics: Vec<ExactExchangeDiagnostic>,
) -> ExactImportResult {
    let stats = ExactImportStats { vertices: topology.vertices.len(), edges: topology.edges.len(),
        faces: topology.faces.len(), shells: topology.shells.len(), solids: topology.solids.len() };
    ExactImportResult {
        format,
        topology,
        provenance,
        metadata,
        stats,
        source_entity_count,
        embedded_unit,
        diagnostics,
    }
}
