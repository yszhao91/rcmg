//! PMI 标准约束的确定性校验。

use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{
    DatumDefinition, DimensionSpecification, DimensionTolerance, GeometricCharacteristic,
    GeometricToleranceFrame, PmiSemantic, SurfaceTextureSpecification, WeldSpecification,
};

/// PMI 诊断严重程度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PmiSeverity {
    /// 不阻止数据交换或保存，但需要人工确认。
    Warning,
    /// 语义无效，不能作为权威 PMI 使用。
    Error,
}

/// 稳定的 PMI 诊断代码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PmiDiagnosticCode {
    /// 名义值无效。
    InvalidNominal,
    /// 公差值或上下界无效。
    InvalidTolerance,
    /// 配合代号无效。
    InvalidFitDesignation,
    /// 基准标识符无效。
    InvalidDatumIdentifier,
    /// 基准缺少稳定目标。
    MissingDatumTarget,
    /// 同一控制框重复引用基准。
    DuplicateDatumReference,
    /// 基准引用层级超过标准上限。
    TooManyDatumReferences,
    /// 当前几何特征不允许基准。
    DatumNotAllowed,
    /// 当前几何特征缺少基准。
    DatumRequired,
    /// 当前几何特征不允许实体条件。
    MaterialConditionNotAllowed,
    /// 投影公差带使用无效。
    ProjectedZoneNotAllowed,
    /// 自由状态修饰符使用无效。
    FreeStateNotAllowed,
    /// 非对称轮廓修饰符使用无效。
    UnequalProfileNotAllowed,
    /// 表面纹理定义无效。
    InvalidSurfaceTexture,
    /// 焊接定义无效。
    InvalidWeld,
    /// 注释文本为空。
    EmptyNote,
}

/// 单条可机器处理的 PMI 诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PmiDiagnostic {
    /// 严重程度。
    pub severity: PmiSeverity,
    /// 稳定诊断代码。
    pub code: PmiDiagnosticCode,
    /// 面向用户的说明。
    pub message: String,
}

/// PMI 校验汇总。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PmiValidation {
    /// 是否不存在错误级诊断。
    pub valid: bool,
    /// 确定性诊断列表。
    pub diagnostics: Vec<PmiDiagnostic>,
}

impl PmiSemantic {
    /// 按共享 PMI 语义规则执行确定性校验。
    pub fn validate(&self) -> PmiValidation {
        let mut diagnostics = Vec::new();
        match self {
            Self::Dimension(value) => validate_dimension(value, &mut diagnostics),
            Self::Datum(value) => validate_datum(value, &mut diagnostics),
            Self::GeometricTolerance(value) => {
                validate_geometric_tolerance(value, &mut diagnostics)
            }
            Self::SurfaceTexture(value) => validate_surface(value, &mut diagnostics),
            Self::Weld(value) => validate_weld(value, &mut diagnostics),
            Self::Note(value) if value.trim().is_empty() => {
                diagnostics.push(error(PmiDiagnosticCode::EmptyNote, "PMI 注释不能为空"))
            }
            Self::Note(_) => {}
        }
        PmiValidation {
            valid: diagnostics
                .iter()
                .all(|item| item.severity != PmiSeverity::Error),
            diagnostics,
        }
    }
}

fn validate_dimension(value: &DimensionSpecification, output: &mut Vec<PmiDiagnostic>) {
    if !value.nominal.is_finite() || value.nominal < 0.0 {
        output.push(error(
            PmiDiagnosticCode::InvalidNominal,
            "尺寸名义值必须是有限非负数",
        ));
    }
    match &value.tolerance {
        DimensionTolerance::None => {}
        DimensionTolerance::Symmetric { value } if value.is_finite() && *value >= 0.0 => {}
        DimensionTolerance::Deviation { upper, lower }
            if upper.is_finite() && lower.is_finite() && upper >= lower => {}
        DimensionTolerance::Limits { upper, lower }
            if upper.is_finite()
                && lower.is_finite()
                && upper >= lower
                && value.nominal >= *lower
                && value.nominal <= *upper => {}
        DimensionTolerance::Fit { designation } if !designation.trim().is_empty() => {}
        DimensionTolerance::Fit { .. } => output.push(error(
            PmiDiagnosticCode::InvalidFitDesignation,
            "尺寸配合代号不能为空",
        )),
        _ => output.push(error(
            PmiDiagnosticCode::InvalidTolerance,
            "尺寸公差数值或上下界关系无效",
        )),
    }
}

fn validate_datum(value: &DatumDefinition, output: &mut Vec<PmiDiagnostic>) {
    if !valid_datum_identifier(&value.identifier) {
        output.push(error(
            PmiDiagnosticCode::InvalidDatumIdentifier,
            "基准标识符必须由 1 至 3 个大写 ASCII 字母或数字组成",
        ));
    }
    if value.target_reference.trim().is_empty() {
        output.push(error(
            PmiDiagnosticCode::MissingDatumTarget,
            "基准必须关联稳定模型引用",
        ));
    }
}

fn validate_geometric_tolerance(value: &GeometricToleranceFrame, output: &mut Vec<PmiDiagnostic>) {
    if !value.tolerance.is_finite() || value.tolerance <= 0.0 {
        output.push(error(
            PmiDiagnosticCode::InvalidTolerance,
            "几何公差值必须是有限正数",
        ));
    }
    if value.datums.len() > 3 {
        output.push(error(
            PmiDiagnosticCode::TooManyDatumReferences,
            "特征控制框最多包含三个有序基准",
        ));
    }
    let mut identifiers = BTreeSet::new();
    for datum in &value.datums {
        if !valid_datum_identifier(&datum.identifier) {
            output.push(error(
                PmiDiagnosticCode::InvalidDatumIdentifier,
                "特征控制框包含无效基准标识符",
            ));
        }
        if !identifiers.insert(&datum.identifier) {
            output.push(error(
                PmiDiagnosticCode::DuplicateDatumReference,
                "特征控制框不能重复引用同一基准",
            ));
        }
    }
    if value.characteristic.is_form() && !value.datums.is_empty() {
        output.push(error(
            PmiDiagnosticCode::DatumNotAllowed,
            "形状公差不能引用基准",
        ));
    }
    if value.characteristic.requires_datum() && value.datums.is_empty() {
        output.push(error(
            PmiDiagnosticCode::DatumRequired,
            "该几何特征必须引用至少一个基准",
        ));
    }
    if value.material_condition.is_some()
        && !matches!(
            value.characteristic,
            GeometricCharacteristic::Position
                | GeometricCharacteristic::Coaxiality
                | GeometricCharacteristic::Symmetry
        )
    {
        output.push(error(
            PmiDiagnosticCode::MaterialConditionNotAllowed,
            "该几何特征不允许实体条件修饰符",
        ));
    }
    if value.projected_zone_height.is_some_and(|height| {
        !height.is_finite()
            || height <= 0.0
            || value.characteristic != GeometricCharacteristic::Position
    }) {
        output.push(error(
            PmiDiagnosticCode::ProjectedZoneNotAllowed,
            "投影公差带仅允许用于位置度且高度必须为正",
        ));
    }
    if value.free_state && !(value.characteristic.is_form() || value.characteristic.is_profile()) {
        output.push(error(
            PmiDiagnosticCode::FreeStateNotAllowed,
            "自由状态修饰符只适用于形状或轮廓公差",
        ));
    }
    if value
        .unequal_profile_offset
        .is_some_and(|offset| !offset.is_finite() || !value.characteristic.is_profile())
    {
        output.push(error(
            PmiDiagnosticCode::UnequalProfileNotAllowed,
            "非对称分布只适用于轮廓公差",
        ));
    }
}

fn validate_surface(value: &SurfaceTextureSpecification, output: &mut Vec<PmiDiagnostic>) {
    let valid_optional_positive =
        |value: Option<f64>| value.is_none_or(|item| item.is_finite() && item > 0.0);
    if !value.roughness_ra.is_finite()
        || value.roughness_ra <= 0.0
        || !valid_optional_positive(value.roughness_rz)
        || !valid_optional_positive(value.sampling_length)
        || value
            .machining_allowance
            .is_some_and(|item| !item.is_finite() || item < 0.0)
        || value
            .process
            .as_ref()
            .is_some_and(|item| item.trim().is_empty())
    {
        output.push(error(
            PmiDiagnosticCode::InvalidSurfaceTexture,
            "表面纹理参数、加工余量或工艺说明无效",
        ));
    }
}

fn validate_weld(value: &WeldSpecification, output: &mut Vec<PmiDiagnostic>) {
    let positive = |value: Option<f64>| value.is_none_or(|item| item.is_finite() && item > 0.0);
    let custom_empty =
        matches!(&value.weld_type, super::WeldType::Other(name) if name.trim().is_empty());
    if custom_empty
        || !positive(value.size)
        || !positive(value.length)
        || !positive(value.pitch)
        || value
            .process_reference
            .as_ref()
            .is_some_and(|item| item.trim().is_empty())
    {
        output.push(error(
            PmiDiagnosticCode::InvalidWeld,
            "焊缝类型、尺寸、长度、节距或工艺引用无效",
        ));
    }
}

fn valid_datum_identifier(value: &str) -> bool {
    (1..=3).contains(&value.len())
        && value
            .bytes()
            .all(|item| item.is_ascii_uppercase() || item.is_ascii_digit())
}

fn error(code: PmiDiagnosticCode, message: &str) -> PmiDiagnostic {
    PmiDiagnostic {
        severity: PmiSeverity::Error,
        code,
        message: message.to_string(),
    }
}
