//! RCMG 统一错误类型
//!
//! 提供项目范围内的统一错误处理机制

extern crate alloc;
use alloc::string::String;

/// RCMG 统一错误类型
#[derive(Debug, Clone, PartialEq)]
pub enum RcmgError {
    /// 无效的输入参数
    InvalidInput(String),

    /// 维度不匹配
    DimensionMismatch {
        /// 期望的维度
        expected: usize,
        /// 实际的维度
        got: usize,
    },

    /// 数值不稳定
    NumericalInstability(String),

    /// 迭代未收敛
    NotConverged {
        /// 迭代次数
        iterations: usize,
        /// 最终残差
        residual: f64,
    },

    /// 索引越界
    OutOfBounds {
        /// 访问的索引
        index: usize,
        /// 容器长度
        len: usize,
    },

    /// 不支持的操作
    Unsupported(String),

    /// 空输入
    EmptyInput,

    /// 零向量或零法向量
    ZeroVector,

    /// 无效的几何体
    InvalidGeometry(String),

    /// 无效的索引引用
    InvalidReference,

    /// 求解失败
    SolveFailed(String),

    /// 约束冲突
    ConflictingConstraints,

    /// 过约束
    OverConstrained,

    /// 欠约束
    UnderConstrained,

    /// IO 错误（仅在 std 环境下）
    #[cfg(feature = "std")]
    Io(String),

    /// 解析错误
    ParseError(String),
}

/// RCMG 统一结果类型
pub type Result<T> = core::result::Result<T, RcmgError>;

#[cfg(feature = "std")]
impl std::error::Error for RcmgError {}

impl core::fmt::Display for RcmgError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RcmgError::InvalidInput(msg) => write!(f, "无效的输入: {}", msg),
            RcmgError::DimensionMismatch { expected, got } => {
                write!(f, "维度不匹配: 期望 {}, 实际 {}", expected, got)
            }
            RcmgError::NumericalInstability(msg) => write!(f, "数值不稳定: {}", msg),
            RcmgError::NotConverged {
                iterations,
                residual,
            } => {
                write!(f, "未收敛: {} 次迭代后残差为 {}", iterations, residual)
            }
            RcmgError::OutOfBounds { index, len } => {
                write!(f, "索引越界: 索引 {} 超出范围 [0, {})", index, len)
            }
            RcmgError::Unsupported(msg) => write!(f, "不支持的操作: {}", msg),
            RcmgError::EmptyInput => write!(f, "输入为空"),
            RcmgError::ZeroVector => write!(f, "零向量或零法向量"),
            RcmgError::InvalidGeometry(msg) => write!(f, "无效的几何体: {}", msg),
            RcmgError::InvalidReference => write!(f, "无效的索引引用"),
            RcmgError::SolveFailed(msg) => write!(f, "求解失败: {}", msg),
            RcmgError::ConflictingConstraints => write!(f, "约束冲突"),
            RcmgError::OverConstrained => write!(f, "过约束"),
            RcmgError::UnderConstrained => write!(f, "欠约束"),
            #[cfg(feature = "std")]
            RcmgError::Io(msg) => write!(f, "IO 错误: {}", msg),
            RcmgError::ParseError(msg) => write!(f, "解析错误: {}", msg),
        }
    }
}

#[cfg(feature = "std")]
impl From<std::io::Error> for RcmgError {
    fn from(err: std::io::Error) -> Self {
        RcmgError::Io(err.to_string())
    }
}
