//! IFC（Industry Foundation Classes）数据模型
//!
//! 提供建筑构件的基础数据结构。

use alloc::string::String;
use rcmg_core::{Quat, XYZ};

/// IFC 实体类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IfcEntityType {
    /// 墙
    Wall,
    /// 柱
    Column,
    /// 梁
    Beam,
    /// 板
    Slab,
    /// 门
    Door,
    /// 窗
    Window,
    /// 楼梯
    Stair,
    /// 屋顶
    Roof,
    /// 空间
    Space,
}

/// IFC 实体基类
#[derive(Debug, Clone)]
pub struct IfcEntity {
    /// 全局唯一标识符
    pub guid: String,
    /// 实体类型
    pub entity_type: IfcEntityType,
    /// 名称
    pub name: String,
    /// 描述
    pub description: String,
    /// 位置（世界坐标）
    pub position: XYZ<f64>,
    /// 旋转（四元数）
    pub rotation: Quat<f64>,
}

impl IfcEntity {
    /// 创建新的 IFC 实体
    pub fn new(
        guid: String,
        entity_type: IfcEntityType,
        name: String,
        position: XYZ<f64>,
        rotation: Quat<f64>,
    ) -> Self {
        Self {
            guid,
            entity_type,
            name,
            description: String::new(),
            position,
            rotation,
        }
    }

    /// 设置描述
    pub fn with_description(mut self, description: String) -> Self {
        self.description = description;
        self
    }
}

/// 墙
#[derive(Debug, Clone)]
pub struct IfcWall {
    /// 基础实体
    pub entity: IfcEntity,
    /// 长度（米）
    pub length: f64,
    /// 高度（米）
    pub height: f64,
    /// 厚度（米）
    pub thickness: f64,
}

impl IfcWall {
    /// 创建新墙
    pub fn new(
        guid: String,
        name: String,
        position: XYZ<f64>,
        rotation: Quat<f64>,
        length: f64,
        height: f64,
        thickness: f64,
    ) -> Self {
        Self {
            entity: IfcEntity::new(guid, IfcEntityType::Wall, name, position, rotation),
            length,
            height,
            thickness,
        }
    }

    /// 计算体积（立方米）
    pub fn volume(&self) -> f64 {
        self.length * self.height * self.thickness
    }

    /// 计算表面积（平方米）
    pub fn surface_area(&self) -> f64 {
        2.0 * (self.length * self.height
            + self.length * self.thickness
            + self.height * self.thickness)
    }
}

/// 柱
#[derive(Debug, Clone)]
pub struct IfcColumn {
    /// 基础实体
    pub entity: IfcEntity,
    /// 宽度（米）
    pub width: f64,
    /// 深度（米）
    pub depth: f64,
    /// 高度（米）
    pub height: f64,
}

impl IfcColumn {
    /// 创建新柱
    pub fn new(
        guid: String,
        name: String,
        position: XYZ<f64>,
        rotation: Quat<f64>,
        width: f64,
        depth: f64,
        height: f64,
    ) -> Self {
        Self {
            entity: IfcEntity::new(guid, IfcEntityType::Column, name, position, rotation),
            width,
            depth,
            height,
        }
    }

    /// 计算体积（立方米）
    pub fn volume(&self) -> f64 {
        self.width * self.depth * self.height
    }

    /// 计算表面积（平方米）
    pub fn surface_area(&self) -> f64 {
        2.0 * (self.width * self.depth + self.width * self.height + self.depth * self.height)
    }
}

/// 梁
#[derive(Debug, Clone)]
pub struct IfcBeam {
    /// 基础实体
    pub entity: IfcEntity,
    /// 长度（米）
    pub length: f64,
    /// 宽度（米）
    pub width: f64,
    /// 高度（米）
    pub height: f64,
}

impl IfcBeam {
    /// 创建新梁
    pub fn new(
        guid: String,
        name: String,
        position: XYZ<f64>,
        rotation: Quat<f64>,
        length: f64,
        width: f64,
        height: f64,
    ) -> Self {
        Self {
            entity: IfcEntity::new(guid, IfcEntityType::Beam, name, position, rotation),
            length,
            width,
            height,
        }
    }

    /// 计算体积（立方米）
    pub fn volume(&self) -> f64 {
        self.length * self.width * self.height
    }

    /// 计算表面积（平方米）
    pub fn surface_area(&self) -> f64 {
        2.0 * (self.length * self.width + self.length * self.height + self.width * self.height)
    }
}

/// 板
#[derive(Debug, Clone)]
pub struct IfcSlab {
    /// 基础实体
    pub entity: IfcEntity,
    /// 长度（米）
    pub length: f64,
    /// 宽度（米）
    pub width: f64,
    /// 厚度（米）
    pub thickness: f64,
}

impl IfcSlab {
    /// 创建新板
    pub fn new(
        guid: String,
        name: String,
        position: XYZ<f64>,
        rotation: Quat<f64>,
        length: f64,
        width: f64,
        thickness: f64,
    ) -> Self {
        Self {
            entity: IfcEntity::new(guid, IfcEntityType::Slab, name, position, rotation),
            length,
            width,
            thickness,
        }
    }

    /// 计算体积（立方米）
    pub fn volume(&self) -> f64 {
        self.length * self.width * self.thickness
    }

    /// 计算表面积（平方米）
    pub fn surface_area(&self) -> f64 {
        2.0 * (self.length * self.width
            + self.length * self.thickness
            + self.width * self.thickness)
    }
}

/// 门
#[derive(Debug, Clone)]
pub struct IfcDoor {
    /// 基础实体
    pub entity: IfcEntity,
    /// 宽度（米）
    pub width: f64,
    /// 高度（米）
    pub height: f64,
    /// 厚度（米）
    pub thickness: f64,
}

impl IfcDoor {
    /// 创建新门
    pub fn new(
        guid: String,
        name: String,
        position: XYZ<f64>,
        rotation: Quat<f64>,
        width: f64,
        height: f64,
        thickness: f64,
    ) -> Self {
        Self {
            entity: IfcEntity::new(guid, IfcEntityType::Door, name, position, rotation),
            width,
            height,
            thickness,
        }
    }

    /// 计算面积（平方米）
    pub fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// 窗
#[derive(Debug, Clone)]
pub struct IfcWindow {
    /// 基础实体
    pub entity: IfcEntity,
    /// 宽度（米）
    pub width: f64,
    /// 高度（米）
    pub height: f64,
}

impl IfcWindow {
    /// 创建新窗
    pub fn new(
        guid: String,
        name: String,
        position: XYZ<f64>,
        rotation: Quat<f64>,
        width: f64,
        height: f64,
    ) -> Self {
        Self {
            entity: IfcEntity::new(guid, IfcEntityType::Window, name, position, rotation),
            width,
            height,
        }
    }

    /// 计算面积（平方米）
    pub fn area(&self) -> f64 {
        self.width * self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate alloc;
    use alloc::string::ToString;

    #[test]
    fn test_ifc_wall() {
        let wall = IfcWall::new(
            "wall-001".to_string(),
            "外墙".to_string(),
            XYZ::new(0.0, 0.0, 0.0),
            Quat::identity(),
            5.0,
            3.0,
            0.2,
        );

        assert_eq!(wall.entity.entity_type, IfcEntityType::Wall);
        assert_eq!(wall.length, 5.0);
        assert_eq!(wall.height, 3.0);
        assert_eq!(wall.thickness, 0.2);
        assert_eq!(wall.volume(), 3.0); // 5 * 3 * 0.2
    }

    #[test]
    fn test_ifc_column() {
        let column = IfcColumn::new(
            "col-001".to_string(),
            "柱子".to_string(),
            XYZ::new(0.0, 0.0, 0.0),
            Quat::identity(),
            0.4,
            0.4,
            3.0,
        );

        assert_eq!(column.entity.entity_type, IfcEntityType::Column);
        assert!((column.volume() - 0.48).abs() < 1e-10); // 0.4 * 0.4 * 3.0
    }

    #[test]
    fn test_ifc_beam() {
        let beam = IfcBeam::new(
            "beam-001".to_string(),
            "梁".to_string(),
            XYZ::new(0.0, 0.0, 3.0),
            Quat::identity(),
            5.0,
            0.3,
            0.5,
        );

        assert_eq!(beam.entity.entity_type, IfcEntityType::Beam);
        assert_eq!(beam.volume(), 0.75); // 5.0 * 0.3 * 0.5
    }

    #[test]
    fn test_ifc_slab() {
        let slab = IfcSlab::new(
            "slab-001".to_string(),
            "楼板".to_string(),
            XYZ::new(0.0, 0.0, 0.0),
            Quat::identity(),
            10.0,
            8.0,
            0.15,
        );

        assert_eq!(slab.entity.entity_type, IfcEntityType::Slab);
        assert_eq!(slab.volume(), 12.0); // 10.0 * 8.0 * 0.15
    }

    #[test]
    fn test_ifc_door() {
        let door = IfcDoor::new(
            "door-001".to_string(),
            "门".to_string(),
            XYZ::new(2.0, 0.0, 0.0),
            Quat::identity(),
            0.9,
            2.1,
            0.05,
        );

        assert_eq!(door.entity.entity_type, IfcEntityType::Door);
        assert!((door.area() - 1.89).abs() < 1e-10); // 0.9 * 2.1
    }

    #[test]
    fn test_ifc_window() {
        let window = IfcWindow::new(
            "win-001".to_string(),
            "窗".to_string(),
            XYZ::new(2.5, 0.0, 1.0),
            Quat::identity(),
            1.2,
            1.5,
        );

        assert_eq!(window.entity.entity_type, IfcEntityType::Window);
        assert!((window.area() - 1.8).abs() < 1e-10); // 1.2 * 1.5
    }
}
