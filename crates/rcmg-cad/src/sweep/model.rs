//! 扫掠参数、结果和错误契约。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

use crate::features::Profile;

/// 实体扫掠参数。
#[derive(Debug, Clone)]
pub struct SweepParams<T: FloatScalar> {
    /// 闭合轮廓。
    pub profile: Profile,
    /// 有序路径采样点。
    pub path_points: Vec<XYZ<T>>,
    /// 沿全路径累计扭转角，单位为弧度。
    pub twist: Option<T>,
    /// 起始轮廓缩放。
    pub scale_start: T,
    /// 结束轮廓缩放。
    pub scale_end: T,
}

/// 扫掠网格结果。
#[derive(Debug, Clone, PartialEq)]
pub struct SweepResult<T: FloatScalar> {
    /// 焊接顶点。
    pub vertices: Vec<XYZ<T>>,
    /// 三角形索引，每三个索引组成一个三角形。
    pub indices: Vec<usize>,
}

/// 扫掠失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepError {
    /// 路径点不足。
    InsufficientPathPoints,
    /// 轮廓点不足。
    InsufficientProfilePoints,
    /// 路径标架无法建立。
    InvalidPathFrame,
    /// 缩放、扭转或轮廓坐标无效。
    InvalidParameter,
}

impl core::fmt::Display for SweepError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InsufficientPathPoints => write!(formatter, "扫掠路径至少需要两个点"),
            Self::InsufficientProfilePoints => write!(formatter, "扫掠轮廓至少需要三个点"),
            Self::InvalidPathFrame => write!(formatter, "扫掠路径无法建立旋转最小化标架"),
            Self::InvalidParameter => write!(formatter, "扫掠缩放、扭转或轮廓参数无效"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for SweepError {}
