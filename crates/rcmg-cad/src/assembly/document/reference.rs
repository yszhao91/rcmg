//! 外部、嵌入式、参数化与目录零件引用。

use alloc::{collections::BTreeMap, string::String, vec::Vec};

/// 对零件定义的持久引用。
#[derive(Debug, Clone)]
pub enum PartReference {
    /// 标准件或企业零件库中的稳定目录引用。
    Catalog {
        /// 跨文档稳定目录 ID。
        catalog_id: String,
    },
    /// 外部文件引用。
    External {
        /// 文件路径。
        path: String,
        /// 已识别交换格式。
        format: PartFormat,
    },
    /// 嵌入式序列化零件。
    Internal {
        /// 原生零件字节。
        data: Vec<u8>,
    },
    /// 由命名生成器和参数表产生的零件。
    Parametric {
        /// 生成参数。
        parameters: BTreeMap<String, f32>,
        /// 生成器稳定名称。
        generator: String,
    },
}

impl PartReference {
    /// 创建稳定目录零件引用。
    pub fn catalog(catalog_id: impl Into<String>) -> Self {
        Self::Catalog {
            catalog_id: catalog_id.into(),
        }
    }
    /// 创建外部文件引用并推断格式。
    pub fn external(path: impl Into<String>) -> Self {
        let path = path.into();
        let format = PartFormat::from_extension(&path);
        Self::External { path, format }
    }
    /// 创建嵌入式零件引用。
    pub fn internal(data: Vec<u8>) -> Self { Self::Internal { data } }
    /// 创建参数化零件引用。
    pub fn parametric(generator: impl Into<String>, parameters: BTreeMap<String, f32>) -> Self {
        Self::Parametric { generator: generator.into(), parameters }
    }
}

/// 外部零件交换格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartFormat {
    /// STEP。
    STEP,
    /// IGES。
    IGES,
    /// STL。
    STL,
    /// Wavefront OBJ。
    OBJ,
    /// RCMG 原生格式。
    Native,
    /// 未识别格式。
    Unknown,
}

impl PartFormat {
    /// 从路径扩展名推断格式，忽略 ASCII 大小写。
    pub fn from_extension(path: &str) -> Self {
        let extension = path.rsplit('.').next().unwrap_or_default();
        if extension.eq_ignore_ascii_case("step") || extension.eq_ignore_ascii_case("stp") { Self::STEP }
        else if extension.eq_ignore_ascii_case("iges") || extension.eq_ignore_ascii_case("igs") { Self::IGES }
        else if extension.eq_ignore_ascii_case("stl") { Self::STL }
        else if extension.eq_ignore_ascii_case("obj") { Self::OBJ }
        else if extension.eq_ignore_ascii_case("rcmg") { Self::Native }
        else { Self::Unknown }
    }
}
