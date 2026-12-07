//! 材质标签与面角 UV 的独立数据/预算合同；不隐含平滑 UV 或锐边权重。

use super::super::{CatmullClarkError, CatmullClarkResult};
use alloc::vec::Vec;
use core::fmt;

/// 与原面顺序和面角顺序对应的属性；UV 按面角展开，不跨接缝合并。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CatmullClarkAttributes {
    /// 每面一个离散材质编号；子面原样继承，None 表示没有此通道。
    pub face_materials: Option<Vec<u32>>,
    /// 各 UV 通道按面顺序、面内顶点顺序扁平展开；允许超出 `[0,1]`。
    pub corner_uvs: Vec<Vec<[f32; 2]>>,
}

/// 属性预算与位置/拓扑预算分开；数量单位为二维 UV 值对，不是字节或时限。
#[derive(Debug, Clone, Copy)]
pub struct CatmullClarkAttributeLimits {
    /// UV 通道数量上限。
    pub max_uv_channels: usize,
    /// 所有输入通道的 UV 值对总量上限。
    pub max_input_uv_values: usize,
    /// 每级所有输出通道的 UV 值对总量上限。
    pub max_output_uv_values: usize,
}

impl Default for CatmullClarkAttributeLimits {
    fn default() -> Self {
        Self {
            max_uv_channels: 4,
            max_input_uv_values: 131_072,
            max_output_uv_values: 2_097_152,
        }
    }
}

/// 属性超限的资源类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatmullClarkAttributeBudget {
    /// 通道数。
    UvChannels,
    /// 输入二维值对。
    InputUvValues,
    /// 输出二维值对。
    OutputUvValues,
}

/// 明确返回校验或预算错误，不发布部分结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatmullClarkAttributeError {
    /// 原位置/拓扑核拒绝请求。
    Geometry(CatmullClarkError),
    /// 属性额度必须为正。
    InvalidLimits,
    /// 材质数量必须等于面数。
    MaterialCount {
        /// 原输入面数。
        expected: usize,
        /// 实际材质编号数量。
        actual: usize,
    },
    /// 每个 UV 通道必须覆盖所有面角。
    UvCount {
        /// 从零开始的 UV 通道。
        channel: usize,
        /// 原面角总数。
        expected: usize,
        /// 实际二维值对数量。
        actual: usize,
    },
    /// UV 输入或输出非有限。
    NonFiniteUv {
        /// 从零开始的 UV 通道。
        channel: usize,
        /// 从零开始的扁平面角位置。
        corner: usize,
    },
    /// 属性请求超过调用方额度。
    BudgetExceeded {
        /// 超限的属性资源。
        resource: CatmullClarkAttributeBudget,
        /// 请求数量。
        requested: usize,
        /// 调用方允许的最大数量。
        maximum: usize,
    },
    /// 数量计算溢出。
    SizeOverflow,
}

impl From<CatmullClarkError> for CatmullClarkAttributeError {
    fn from(error: CatmullClarkError) -> Self {
        Self::Geometry(error)
    }
}

impl fmt::Display for CatmullClarkAttributeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Geometry(error) => error.fmt(formatter),
            Self::InvalidLimits => formatter.write_str("属性预算必须为正数"),
            Self::MaterialCount { expected, actual } => {
                write!(formatter, "面材质数量{actual}必须等于面数{expected}")
            }
            Self::UvCount {
                channel,
                expected,
                actual,
            } => write!(
                formatter,
                "UV通道{channel}数量{actual}必须等于面角数{expected}"
            ),
            Self::NonFiniteUv { channel, corner } => {
                write!(formatter, "UV通道{channel}面角{corner}非有限")
            }
            Self::BudgetExceeded {
                resource,
                requested,
                maximum,
            } => write!(
                formatter,
                "属性{resource:?}请求{requested}超过预算{maximum}"
            ),
            Self::SizeOverflow => formatter.write_str("属性规模计算溢出"),
        }
    }
}
impl core::error::Error for CatmullClarkAttributeError {}

/// 原细分结果与对应的属性；位置/拓扑不会重复生成。
#[derive(Debug, Clone, PartialEq)]
pub struct CatmullClarkAttributedResult {
    /// 原唯一位置/拓扑核的输出。
    pub subdivision: CatmullClarkResult,
    /// 与输出面和面角顺序一致的属性。
    pub attributes: CatmullClarkAttributes,
}
