//! 放样参数、结果与错误契约。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

use crate::features::Profile;

/// 离散截面放样参数。
#[derive(Debug, Clone)]
pub struct LoftParams {
    /// 有序闭合截面。
    pub profiles: Vec<Profile>,
    /// 是否沿截面序列周期闭合。
    pub closed: bool,
}

/// 放样三角网格。
#[derive(Debug, Clone, PartialEq)]
pub struct LoftResult<T: FloatScalar> {
    /// 对应后的截面顶点。
    pub vertices: Vec<XYZ<T>>,
    /// 三角形索引，每三个索引组成一个三角形。
    pub indices: Vec<usize>,
}

/// 放样失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoftError {
    /// 截面数量不足。
    InsufficientProfiles,
    /// 兼容旧调用的截面点数不一致错误；统一重采样后不再产生。
    InconsistentProfileSizes,
    /// 截面点数不足。
    InsufficientProfilePoints,
    /// 截面坐标、周长或尺度退化。
    InvalidProfile,
    /// 截面接缝和绕向无法建立一致对应。
    CorrespondenceFailed,
    /// 原路径核报告的数值表示、输入或资源失败，保留来源诊断。
    PathPreparation(rcmg_curve::PolylinePathError),
}

impl core::fmt::Display for LoftError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InsufficientProfiles => write!(formatter, "放样至少需要两个截面"),
            Self::InconsistentProfileSizes => write!(formatter, "放样截面离散点数不一致"),
            Self::InsufficientProfilePoints => write!(formatter, "每个放样截面至少需要三个点"),
            Self::InvalidProfile => write!(formatter, "放样截面坐标、周长或尺度退化"),
            Self::CorrespondenceFailed => write!(formatter, "放样截面无法建立一致对应"),
            Self::PathPreparation(error) => write!(formatter, "放样路径准备失败：{error}"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for LoftError {}
