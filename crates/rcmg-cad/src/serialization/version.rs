//! 装配文档序列化版本与迁移。

use super::schema::AssemblySchema;
use alloc::string::{String, ToString};
use core::fmt;

/// 当前写出的装配文档版本。
pub const CURRENT_ASSEMBLY_SCHEMA_VERSION: &str = "1.3.0";

/// 当前读取器支持的最早装配文档版本。
pub const MIN_SUPPORTED_ASSEMBLY_SCHEMA_VERSION: &str = "1.0.0";

/// 解析后的语义化版本。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AssemblySchemaVersion {
    /// 主版本。
    pub major: u16,
    /// 次版本。
    pub minor: u16,
    /// 修订版本。
    pub patch: u16,
}

impl AssemblySchemaVersion {
    /// 创建版本。
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self { major, minor, patch }
    }

    /// 解析严格的 `major.minor.patch` 版本。
    pub fn parse(value: &str) -> Result<Self, AssemblySchemaVersionError> {
        let mut parts = value.split('.');
        let major = parse_part(parts.next(), value)?;
        let minor = parse_part(parts.next(), value)?;
        let patch = parse_part(parts.next(), value)?;
        if parts.next().is_some() {
            return Err(AssemblySchemaVersionError::Invalid(value.to_string()));
        }
        Ok(Self::new(major, minor, patch))
    }
}

impl fmt::Display for AssemblySchemaVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// 版本解析、兼容性或迁移错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssemblySchemaVersionError {
    /// 版本字符串不符合语义化版本格式。
    Invalid(String),
    /// 文档早于最低支持版本。
    TooOld {
        /// 文档版本。
        found: AssemblySchemaVersion,
        /// 最低支持版本。
        minimum: AssemblySchemaVersion,
    },
    /// 文档由更高版本写出。
    Future {
        /// 文档版本。
        found: AssemblySchemaVersion,
        /// 当前版本。
        current: AssemblySchemaVersion,
    },
}

impl fmt::Display for AssemblySchemaVersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(value) => write!(formatter, "装配文档版本格式非法: {value}"),
            Self::TooOld { found, minimum } => {
                write!(formatter, "装配文档版本 {found} 早于最低支持版本 {minimum}")
            }
            Self::Future { found, current } => {
                write!(formatter, "装配文档版本 {found} 高于当前版本 {current}")
            }
        }
    }
}

impl std::error::Error for AssemblySchemaVersionError {}

/// 校验版本是否在当前读取器支持范围内。
pub fn validate_assembly_schema_version(
    value: &str,
) -> Result<AssemblySchemaVersion, AssemblySchemaVersionError> {
    let found = AssemblySchemaVersion::parse(value)?;
    let minimum = AssemblySchemaVersion::parse(MIN_SUPPORTED_ASSEMBLY_SCHEMA_VERSION)?;
    let current = AssemblySchemaVersion::parse(CURRENT_ASSEMBLY_SCHEMA_VERSION)?;
    if found < minimum {
        return Err(AssemblySchemaVersionError::TooOld { found, minimum });
    }
    if found > current {
        return Err(AssemblySchemaVersionError::Future { found, current });
    }
    Ok(found)
}

/// 将受支持的旧装配文档规范化到当前内存版本。
///
/// 新增字段由 schema 的 `serde(default)` 提供结构默认值；本函数负责版本范围检查和
/// 显式版本推进，后续有语义变化时在此按版本追加确定性迁移步骤。
pub fn migrate_assembly_schema(
    mut schema: AssemblySchema,
) -> Result<AssemblySchema, AssemblySchemaVersionError> {
    let version = validate_assembly_schema_version(&schema.version)?;
    if version <= AssemblySchemaVersion::new(1, 0, 0) {
        migrate_1_0_to_1_1(&mut schema);
    }
    if version <= AssemblySchemaVersion::new(1, 1, 0) {
        migrate_1_1_to_1_2(&mut schema);
    }
    if version <= AssemblySchemaVersion::new(1, 2, 0) {
        migrate_1_2_to_1_3(&mut schema);
    }
    schema.version = CURRENT_ASSEMBLY_SCHEMA_VERSION.to_string();
    Ok(schema)
}

fn migrate_1_0_to_1_1(_schema: &mut AssemblySchema) {
    // 1.1 新字段都有结构默认值，本迁移点用于固定版本链并承接后续语义迁移。
}

fn migrate_1_1_to_1_2(_schema: &mut AssemblySchema) {
    // 1.2 新增装配工艺序列，旧文档由 serde(default) 读取为空集合。
}

fn migrate_1_2_to_1_3(_schema: &mut AssemblySchema) {
    // 1.3 将锁定目标与运动相位纳入配合参考状态；旧文档加载时由当前位姿捕获。
}

fn parse_part(
    part: Option<&str>,
    source: &str,
) -> Result<u16, AssemblySchemaVersionError> {
    part.and_then(|value| value.parse().ok())
        .ok_or_else(|| AssemblySchemaVersionError::Invalid(source.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_future_document() {
        assert!(matches!(
            validate_assembly_schema_version("2.0.0"),
            Err(AssemblySchemaVersionError::Future { .. })
        ));
    }

    #[test]
    fn parses_supported_document() {
        assert_eq!(
            validate_assembly_schema_version("1.0.0").unwrap(),
            AssemblySchemaVersion::new(1, 0, 0)
        );
    }
}
