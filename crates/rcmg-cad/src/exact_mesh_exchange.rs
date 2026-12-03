//! 精确 B-Rep 到标准派生网格格式的兼容导出门面。

extern crate alloc;

use alloc::{string::String, vec::Vec};
use core::fmt;
use rcmg_topo::{BRepTopology, TessellationError, TessellationOptions};

use crate::mesh_exchange::{
    MeshExchangeError, MeshExchangeMetadata, MeshFormat, MeshLengthUnit, encode_mesh,
    exchange_mesh_from_brep,
};

/// 支持的派生网格导出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactMeshExportFormat {
    /// ASCII STL。
    StlAscii,
    /// 二进制 STL。
    StlBinary,
    /// Wavefront OBJ。
    Obj,
}

/// 精确 B-Rep 网格导出参数。
#[derive(Debug, Clone)]
pub struct ExactMeshExportOptions {
    /// 目标格式。
    pub format: ExactMeshExportFormat,
    /// 网格弦高容差。
    pub chord_tolerance: f32,
    /// 曲线自适应细分最大深度。
    pub max_curve_depth: usize,
    /// 对象名称。
    pub object_name: String,
}

impl Default for ExactMeshExportOptions {
    fn default() -> Self {
        Self {
            format: ExactMeshExportFormat::StlBinary,
            chord_tolerance: 1.0e-3,
            max_curve_depth: 16,
            object_name: "xor-model".into(),
        }
    }
}

/// 完成编码的派生网格载荷。
#[derive(Debug, Clone)]
pub struct ExactMeshExport {
    /// 主文件字节。
    pub bytes: Vec<u8>,
    /// MIME 类型。
    pub media_type: &'static str,
    /// 建议扩展名。
    pub extension: &'static str,
    /// 三角形数量。
    pub triangle_count: usize,
    /// 单位、近似误差和属性损失报告。
    pub metadata: MeshExchangeMetadata,
}

/// 精确网格导出失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactMeshExportError {
    /// 配置无效。
    InvalidOptions(&'static str),
    /// 曲面离散失败。
    Tessellation(TessellationError),
    /// 数量超过目标格式上限。
    TooManyTriangles,
    /// 统一网格编码失败。
    Exchange(MeshExchangeError),
}

impl fmt::Display for ExactMeshExportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOptions(message) => write!(formatter, "网格导出参数无效: {message}"),
            Self::Tessellation(error) => write!(formatter, "网格导出离散失败: {error:?}"),
            Self::TooManyTriangles => formatter.write_str("网格数量超过目标格式上限"),
            Self::Exchange(error) => write!(formatter, "网格编码失败: {error}"),
        }
    }
}

/// 按统一弦高预算网格化并编码精确 B-Rep。
pub fn export_exact_mesh(
    topology: &BRepTopology,
    options: ExactMeshExportOptions,
) -> Result<ExactMeshExport, ExactMeshExportError> {
    if !options.chord_tolerance.is_finite() || options.chord_tolerance <= 0.0 {
        return Err(ExactMeshExportError::InvalidOptions("弦高容差必须是有限正数"));
    }
    if options.max_curve_depth == 0 || options.max_curve_depth > 32 {
        return Err(ExactMeshExportError::InvalidOptions("曲线细分深度必须在 1..=32"));
    }
    if options.object_name.trim().is_empty() {
        return Err(ExactMeshExportError::InvalidOptions("对象名称不能为空"));
    }
    let mesh = exchange_mesh_from_brep(
        topology,
        TessellationOptions {
            chord_tolerance: options.chord_tolerance,
            max_curve_depth: options.max_curve_depth,
        },
        &options.object_name,
        MeshLengthUnit::Unknown,
    ).map_err(ExactMeshExportError::Tessellation)?;
    let triangle_count = mesh.triangle_count();
    let format = match options.format {
        ExactMeshExportFormat::StlAscii => MeshFormat::StlAscii,
        ExactMeshExportFormat::StlBinary => MeshFormat::StlBinary,
        ExactMeshExportFormat::Obj => MeshFormat::Obj,
    };
    let payload = encode_mesh(&mesh, format).map_err(|error| match error {
        MeshExchangeError::IndexOverflow => ExactMeshExportError::TooManyTriangles,
        other => ExactMeshExportError::Exchange(other),
    })?;
    Ok(ExactMeshExport {
        bytes: payload.bytes,
        media_type: payload.media_type,
        extension: payload.extension,
        triangle_count,
        metadata: payload.metadata,
    })
}
