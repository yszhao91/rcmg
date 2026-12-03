//! 序列化和文件格式支持
//!
//! 支持多种文件格式：
//! - XOR 原生格式（.xor 二进制、.xory YAML、.xorj JSON）
//! - STEP (.step, .stp)
//! - IGES (.iges, .igs)
//! - OBJ (.obj)
//! - STL (.stl)

mod assembly_binary;

pub mod feature_factory;
mod assembly_sequence_schema;
pub mod expression_codec;
pub mod schema;
pub mod version;
pub mod xor_format;

pub use feature_factory::FeatureFactory;
pub use assembly_sequence_schema::{AssemblySequenceSchema, AssemblyStepSchema};
pub use expression_codec::{expression_from_schema, expression_to_schema};
pub use schema::{
    DocumentSchema, ExpressionSchema, FeatureSchema, ParameterSchema, SerializationError,
};
pub use version::{
    CURRENT_ASSEMBLY_SCHEMA_VERSION, MIN_SUPPORTED_ASSEMBLY_SCHEMA_VERSION,
    AssemblySchemaVersion, AssemblySchemaVersionError, migrate_assembly_schema,
    validate_assembly_schema_version,
};
pub use xor_format::{XorFormat, XorReader, XorWriter};

/// 支持的文件格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileFormat {
    /// XOR 二进制格式 (.xor)
    XorBinary,
    /// XOR YAML 格式 (.xory)
    XorYaml,
    /// XOR JSON 格式 (.xorj)
    XorJson,
    /// STEP 格式 (.step, .stp)
    Step,
    /// IGES 格式 (.iges, .igs)
    Iges,
    /// OBJ 格式 (.obj)
    Obj,
    /// STL 格式 (.stl)
    Stl,
}

impl FileFormat {
    /// 从文件扩展名推断格式
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "xor" => Some(Self::XorBinary),
            "xory" => Some(Self::XorYaml),
            "xorj" => Some(Self::XorJson),
            "step" | "stp" => Some(Self::Step),
            "iges" | "igs" => Some(Self::Iges),
            "obj" => Some(Self::Obj),
            "stl" => Some(Self::Stl),
            _ => None,
        }
    }

    /// 获取默认文件扩展名
    pub fn default_extension(&self) -> &'static str {
        match self {
            Self::XorBinary => "xor",
            Self::XorYaml => "xory",
            Self::XorJson => "xorj",
            Self::Step => "step",
            Self::Iges => "iges",
            Self::Obj => "obj",
            Self::Stl => "stl",
        }
    }

    /// 是否为文本格式
    pub fn is_text(&self) -> bool {
        matches!(
            self,
            Self::XorYaml | Self::XorJson | Self::Step | Self::Iges | Self::Obj
        )
    }

    /// 是否为 XOR 原生格式
    pub fn is_xor_native(&self) -> bool {
        matches!(self, Self::XorBinary | Self::XorYaml | Self::XorJson)
    }

    /// 转换为 XorFormat（仅适用于 XOR 原生格式）
    pub fn to_xor_format(&self) -> Option<XorFormat> {
        match self {
            Self::XorBinary => Some(XorFormat::Binary),
            Self::XorYaml => Some(XorFormat::Yaml),
            Self::XorJson => Some(XorFormat::Json),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_from_extension() {
        assert_eq!(
            FileFormat::from_extension("xor"),
            Some(FileFormat::XorBinary)
        );
        assert_eq!(
            FileFormat::from_extension("xory"),
            Some(FileFormat::XorYaml)
        );
        assert_eq!(
            FileFormat::from_extension("xorj"),
            Some(FileFormat::XorJson)
        );
        assert_eq!(FileFormat::from_extension("STEP"), Some(FileFormat::Step));
        assert_eq!(FileFormat::from_extension("stp"), Some(FileFormat::Step));
        assert_eq!(FileFormat::from_extension("unknown"), None);
    }

    #[test]
    fn test_format_properties() {
        assert!(FileFormat::XorYaml.is_text());
        assert!(!FileFormat::XorBinary.is_text());
        assert!(FileFormat::XorBinary.is_xor_native());
        assert!(!FileFormat::Step.is_xor_native());
    }
}
