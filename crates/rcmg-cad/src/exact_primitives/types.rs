//! 精确基本体的坐标架、容差和错误合同。

extern crate alloc;

use alloc::string::String;
use core::fmt;
use rcmg_core::XYZ;

/// 精确基本体构造选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactPrimitiveOptions {
    /// 建模与拓扑闭合容差。
    pub tolerance: f32,
}

impl Default for ExactPrimitiveOptions {
    fn default() -> Self {
        Self { tolerance: 1.0e-5 }
    }
}

impl ExactPrimitiveOptions {
    pub(crate) fn validate(self) -> Result<Self, ExactPrimitiveError> {
        if !self.tolerance.is_finite() || self.tolerance <= 0.0 {
            return Err(ExactPrimitiveError::InvalidTolerance);
        }
        Ok(self)
    }
}

/// 右手正交坐标架；原点是棱柱类基本体的起始角点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactPrimitiveFrame {
    /// 坐标架原点。
    pub origin: XYZ<f32>,
    /// 单位 X 轴。
    pub x_axis: XYZ<f32>,
    /// 单位 Y 轴。
    pub y_axis: XYZ<f32>,
    /// 单位 Z 轴。
    pub z_axis: XYZ<f32>,
}

impl ExactPrimitiveFrame {
    /// 从原点和两个非共线方向建立正交右手坐标架。
    pub fn from_xy(
        origin: XYZ<f32>,
        x_direction: XYZ<f32>,
        y_direction: XYZ<f32>,
    ) -> Result<Self, ExactPrimitiveError> {
        if !finite(origin) || !finite(x_direction) || !finite(y_direction) {
            return Err(ExactPrimitiveError::InvalidFrame);
        }
        let x_axis = unit(x_direction).ok_or(ExactPrimitiveError::InvalidFrame)?;
        let y_rejected = y_direction - x_axis * y_direction.dot(x_axis);
        let y_axis = unit(y_rejected).ok_or(ExactPrimitiveError::InvalidFrame)?;
        let z_axis = unit(x_axis.cross(y_axis)).ok_or(ExactPrimitiveError::InvalidFrame)?;
        Ok(Self {
            origin,
            x_axis,
            y_axis: z_axis.cross(x_axis),
            z_axis,
        })
    }
}

/// 精确基本体构造失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactPrimitiveError {
    /// 坐标架包含非有限值、零方向或共线方向。
    InvalidFrame,
    /// 一个或多个尺寸无效。
    InvalidDimensions,
    /// 建模容差不是有限正数。
    InvalidTolerance,
    /// 下层精确特征内核拒绝输入。
    Kernel(&'static str),
    /// 生成结果未通过 B-Rep 拓扑校验。
    InvalidTopology(String),
}

impl fmt::Display for ExactPrimitiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFrame => formatter.write_str("精确基本体坐标架无效"),
            Self::InvalidDimensions => formatter.write_str("精确基本体尺寸必须是有限有效值"),
            Self::InvalidTolerance => formatter.write_str("精确基本体容差必须是有限正数"),
            Self::Kernel(message) => write!(formatter, "精确基本体内核构造失败: {message}"),
            Self::InvalidTopology(message) => write!(formatter, "精确基本体拓扑无效: {message}"),
        }
    }
}

pub(crate) fn positive(value: f32) -> bool {
    value.is_finite() && value > 0.0
}

pub(crate) fn non_negative(value: f32) -> bool {
    value.is_finite() && value >= 0.0
}

pub(crate) fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length > 1.0e-12).then(|| value / length)
}

pub(crate) fn perpendicular(axis: XYZ<f32>) -> XYZ<f32> {
    let seed = if axis.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    unit(axis.cross(seed)).unwrap_or(XYZ::new(0.0, 0.0, 1.0))
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
