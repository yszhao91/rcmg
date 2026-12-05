//! 原AABB的校验入口；保留可写字段和EMPTY聚合哨兵，不引入另一种盒数据。
use super::AABB;
use rcmg_core::XYZ;

/// 有限轴对齐包围盒的输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AabbInputError {
    /// 坐标含NaN或无穷。
    NonFinite,
    /// 任一轴的最小值超过最大值。
    Inverted,
}
impl core::fmt::Display for AabbInputError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::NonFinite => "包围盒坐标必须是有限f32",
            Self::Inverted => "包围盒各轴最小坐标必须小于或等于最大坐标",
        })
    }
}
impl core::error::Error for AabbInputError {}

impl AABB {
    /// 从有限有序角点构造原类型；坐标使用同一笛卡尔系，Xor边界长度为m。
    /// 返回值仍是可写AABB，修改字段后须在进入索引前重新校验。
    pub fn try_from_min_max(min: XYZ<f32>, max: XYZ<f32>) -> Result<Self, AabbInputError> {
        let value = Self::from_min_max(min, max);
        value.validate()?;
        Ok(value)
    }
    /// 校验有限/有序合同；EMPTY仅供聚合，不是合法空间查询输入。
    pub fn validate(&self) -> Result<(), AabbInputError> {
        let axes = [
            (self.min.x, self.max.x),
            (self.min.y, self.max.y),
            (self.min.z, self.max.z),
        ];
        if axes
            .iter()
            .any(|(min, max)| !min.is_finite() || !max.is_finite())
        {
            return Err(AabbInputError::NonFinite);
        }
        if axes.iter().any(|(min, max)| min > max) {
            return Err(AabbInputError::Inverted);
        }
        Ok(())
    }
}
