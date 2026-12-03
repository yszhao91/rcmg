//! 网格交换错误合同。

extern crate alloc;

use alloc::string::String;
use core::fmt;

/// 网格交换失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeshExchangeError {
    /// 输入不是有效 UTF-8 文本。
    InvalidUtf8,
    /// 输入语法无效。
    Parse(String),
    /// 网格数据不满足统一模型不变量。
    InvalidMesh(String),
    /// 索引或元素数量超过交换格式上限。
    IndexOverflow,
    /// 格式与操作不匹配。
    Unsupported(String),
}

impl fmt::Display for MeshExchangeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUtf8 => formatter.write_str("网格文本不是有效 UTF-8"),
            Self::Parse(message) => write!(formatter, "网格解析失败: {message}"),
            Self::InvalidMesh(message) => write!(formatter, "网格数据无效: {message}"),
            Self::IndexOverflow => formatter.write_str("网格索引或元素数量超过格式上限"),
            Self::Unsupported(message) => write!(formatter, "网格格式不支持该语义: {message}"),
        }
    }
}
