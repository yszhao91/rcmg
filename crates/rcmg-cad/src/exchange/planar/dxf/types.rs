//! DXF 交换选项与结构化错误；不承载解析器或 Provider。

use alloc::string::String;
use core::fmt::{Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// DXF 读取的资源上限和兼容性策略。
pub struct DxfReadOptions {
    /// 原始来源与规范化 UTF-8 文本分别允许的最大字节数。
    pub maximum_input_bytes: usize,
    /// 允许解析的组码和值对最大数量。
    pub maximum_group_pairs: usize,
    /// 遇到不支持实体时是否立即返回错误。
    pub fail_on_unsupported_entity: bool,
}

impl Default for DxfReadOptions {
    fn default() -> Self {
        Self {
            maximum_input_bytes: 128 * 1024 * 1024,
            maximum_group_pairs: 4_000_000,
            fail_on_unsupported_entity: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// DXF 写出版本及兼容性选项。
pub struct DxfWriteOptions {
    /// HEADER 中写入的 ACADVER 版本标识。
    pub acad_version: &'static str,
}

impl Default for DxfWriteOptions {
    fn default() -> Self {
        Self {
            acad_version: "AC1032",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// DXF 读取或写出失败。
pub struct DxfError {
    /// 可供机器处理的稳定错误码。
    pub code: &'static str,
    /// 面向用户的错误说明。
    pub message: String,
}

impl Display for DxfError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl core::error::Error for DxfError {}

pub(in crate::exchange::planar) fn error(
    code: &'static str,
    message: impl Into<String>,
) -> DxfError {
    DxfError {
        code,
        message: message.into(),
    }
}
