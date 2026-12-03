//! 倒角参数与模式解析。

use rcmg_core::{RcmgError, Result};

/// 倒角定义模式。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChamferMode {
    /// 两侧使用相同距离。
    Symmetric,
    /// 两侧使用独立距离。
    Asymmetric {
        /// 第二侧距离。
        distance2: f32,
    },
    /// 第一侧距离与夹角定义。
    Angle {
        /// 相对第一侧的角度，单位为度，范围为 `(0, 90)`。
        angle_degrees: f32,
    },
    /// 将对称倒角线在拐角平面内平行偏移。
    Offset {
        /// 有符号偏移量，正值指向拐角外侧。
        offset: f32,
    },
}

/// 倒角轮廓离散参数。
#[derive(Debug, Clone, PartialEq)]
pub struct ChamferParams {
    /// 第一侧距离。
    pub distance: f32,
    /// 倒角定义模式。
    pub mode: ChamferMode,
    /// 倒角线离散段数。
    pub segments: usize,
}

impl Default for ChamferParams {
    fn default() -> Self {
        Self { distance: 0.1, mode: ChamferMode::Symmetric, segments: 1 }
    }
}

pub(super) struct ResolvedChamfer {
    pub(super) first_distance: f32,
    pub(super) second_distance: f32,
    pub(super) offset: f32,
}

impl ChamferParams {
    pub(super) fn resolve(&self) -> Result<ResolvedChamfer> {
        if !self.distance.is_finite() || self.distance <= 0.0 {
            return Err(invalid_input("第一侧倒角距离必须是正有限值"));
        }
        if self.segments == 0 {
            return Err(invalid_input("倒角离散段数必须大于零"));
        }
        let (second_distance, offset) = match self.mode {
            ChamferMode::Symmetric => (self.distance, 0.0),
            ChamferMode::Asymmetric { distance2 } => {
                if !distance2.is_finite() || distance2 <= 0.0 {
                    return Err(invalid_input("第二侧倒角距离必须是正有限值"));
                }
                (distance2, 0.0)
            }
            ChamferMode::Angle { angle_degrees } => {
                if !angle_degrees.is_finite() || !(0.0..90.0).contains(&angle_degrees) {
                    return Err(invalid_input("倒角角度必须位于 0 到 90 度之间"));
                }
                let radians = angle_degrees.to_radians();
                (self.distance * radians.tan(), 0.0)
            }
            ChamferMode::Offset { offset } => {
                if !offset.is_finite() || offset == 0.0 {
                    return Err(invalid_input("倒角偏移必须是非零有限值"));
                }
                (self.distance, offset)
            }
        };
        if !second_distance.is_finite() {
            return Err(invalid_input("倒角参数产生了非有限距离"));
        }
        Ok(ResolvedChamfer {
            first_distance: self.distance,
            second_distance,
            offset,
        })
    }
}

fn invalid_input(message: &str) -> RcmgError {
    RcmgError::InvalidInput(message.into())
}
