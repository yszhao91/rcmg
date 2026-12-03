//! STEP 实体映射的类型安全访问器。

use alloc::collections::BTreeMap;

use rcmg_core::{RcmgError, Result, XYZ};

use super::{StepEntity, StepFile};

impl StepFile {
    /// 获取实体
    pub fn get_entity(&self, id: i32) -> Option<&StepEntity> {
        self.entities.get(&id)
    }

    /// 获取所有实体
    pub fn entities(&self) -> &BTreeMap<i32, StepEntity> {
        &self.entities
    }

    /// 返回 DATA 段全部协议实体数量，包括尚未映射到几何模型的实体。
    pub const fn source_entity_count(&self) -> usize { self.source_entity_count }

    /// 返回几何上下文声明的长度单位名称及一个模型单位对应的米数。
    pub fn embedded_length_unit(&self) -> Option<(&str, f64)> {
        self.embedded_length_unit
            .as_ref()
            .map(|(name, meters)| (name.as_str(), *meters))
    }

    /// 返回 STEP PRODUCT 声明的产品显示名称。
    pub fn product_name(&self) -> Option<&str> { self.product_name.as_deref() }

    /// 返回受支持实体携带的协议原始名称。
    pub fn entity_name(&self, id: i32) -> Option<&str> {
        self.entities.get(&id).map(StepEntity::name).filter(|name| !name.is_empty())
    }

    /// 解析笛卡尔点坐标
    pub fn get_point(&self, id: i32) -> Result<XYZ<f32>> {
        match self.get_entity(id) {
            Some(StepEntity::CartesianPoint { coords, .. }) => Ok(*coords),
            Some(_) => Err(RcmgError::InvalidReference),
            None => Err(RcmgError::InvalidReference),
        }
    }

    /// 解析方向向量
    pub fn get_direction(&self, id: i32) -> Result<XYZ<f32>> {
        match self.get_entity(id) {
            Some(StepEntity::Direction { dir, .. }) => Ok(*dir),
            Some(_) => Err(RcmgError::InvalidReference),
            None => Err(RcmgError::InvalidReference),
        }
    }

    /// 解析向量（包含方向和长度）
    pub fn get_vector(&self, id: i32) -> Result<XYZ<f32>> {
        match self.get_entity(id) {
            Some(StepEntity::Vector {
                direction,
                magnitude,
                ..
            }) => {
                let dir = self.get_direction(*direction)?;
                Ok(dir * *magnitude)
            }
            Some(_) => Err(RcmgError::InvalidReference),
            None => Err(RcmgError::InvalidReference),
        }
    }

    /// 解析轴放置的位置
    pub fn get_axis_location(&self, id: i32) -> Result<XYZ<f32>> {
        match self.get_entity(id) {
            Some(StepEntity::Axis2Placement3D { location, .. }) => self.get_point(*location),
            Some(_) => Err(RcmgError::InvalidReference),
            None => Err(RcmgError::InvalidReference),
        }
    }
}
