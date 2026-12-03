//! 当前精确 B-Rep 到 IGES 5.3 流形实体文本的无副作用导出。

mod geometry;
mod pcurve;
mod topology;
mod writer;

use alloc::format;
use alloc::string::{String, ToString};
use core::fmt::{Display, Formatter};

use rcmg_topo::BRepTopology;

pub use topology::export_iges_brep;

/// IGES 文件声明的长度单位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IgesExportLengthUnit {
    /// 毫米。
    Millimeter,
    /// 厘米。
    Centimeter,
    /// 米。
    Meter,
    /// 英寸。
    Inch,
    /// 英尺。
    Foot,
}

impl IgesExportLengthUnit {
    pub(super) const fn flag(self) -> i32 {
        match self {
            Self::Inch => 1, Self::Millimeter => 2, Self::Foot => 4,
            Self::Meter => 6, Self::Centimeter => 10,
        }
    }

    pub(super) const fn global_name(self) -> &'static str {
        match self {
            Self::Millimeter => "MM", Self::Centimeter => "CM", Self::Meter => "M",
            Self::Inch => "INCH", Self::Foot => "FOOT",
        }
    }
}

/// IGES 精确导出参数。
#[derive(Debug, Clone)]
pub struct IgesExportOptions {
    /// Global Section 中的文件名。
    pub file_name: String,
    /// 发送方产品稳定标识。
    pub product_id: String,
    /// 产品显示名称。
    pub product_name: String,
    /// 所有几何数值使用的长度单位。
    pub length_unit: IgesExportLengthUnit,
    /// Global Section 中的最小用户分辨率。
    pub minimum_resolution: f32,
}

impl Default for IgesExportOptions {
    fn default() -> Self {
        Self {
            file_name: "xor-export.iges".to_string(),
            product_id: "xor-model".to_string(),
            product_name: "Xor CAD Model".to_string(),
            length_unit: IgesExportLengthUnit::Millimeter,
            minimum_resolution: 1.0e-6,
        }
    }
}

/// IGES 精确导出失败。
#[derive(Debug, Clone)]
pub enum IgesExportError {
    /// 参数、字符集或拓扑不满足导出契约。
    InvalidInput(String),
    /// 当前 IGES 精确域不能无损表达指定几何。
    UnsupportedGeometry(String),
}

impl Display for IgesExportError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidInput(message) => write!(formatter, "IGES 导出输入无效: {message}"),
            Self::UnsupportedGeometry(message) => write!(formatter, "IGES 导出不支持: {message}"),
        }
    }
}

fn validate(topology: &BRepTopology, options: &IgesExportOptions) -> Result<(), IgesExportError> {
    if topology.solids.is_empty() { return Err(IgesExportError::InvalidInput("模型没有实体".to_string())) }
    topology.validate().map_err(|error| IgesExportError::InvalidInput(error.to_string()))?;
    if !options.minimum_resolution.is_finite() || options.minimum_resolution <= 0.0 {
        return Err(IgesExportError::InvalidInput("minimum_resolution 必须是有限正数".to_string()));
    }
    for (label, value) in [
        ("file_name", &options.file_name),
        ("product_id", &options.product_id),
        ("product_name", &options.product_name),
    ] {
        if !value.is_ascii() || value.contains([',', ';']) {
            return Err(IgesExportError::InvalidInput(format!("{label} 必须是无逗号和分号的 ASCII 文本")));
        }
    }
    Ok(())
}
