//! 空间关系管理
//!
//! 提供建筑构件之间的空间关系计算和管理。

use alloc::string::String;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 空间关系类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialRelationType {
    /// 包含关系（A 包含 B）
    Contains,
    /// 被包含关系（A 被 B 包含）
    ContainedBy,
    /// 相邻关系（A 与 B 相邻）
    Adjacent,
    /// 连接关系（A 与 B 连接）
    Connected,
    /// 支撑关系（A 支撑 B）
    Supports,
    /// 被支撑关系（A 被 B 支撑）
    SupportedBy,
}

/// 空间关系
#[derive(Debug, Clone)]
pub struct SpatialRelation {
    /// 源实体 GUID
    pub source_guid: String,
    /// 目标实体 GUID
    pub target_guid: String,
    /// 关系类型
    pub relation_type: SpatialRelationType,
}

impl SpatialRelation {
    /// 创建新的空间关系
    pub fn new(
        source_guid: String,
        target_guid: String,
        relation_type: SpatialRelationType,
    ) -> Self {
        Self {
            source_guid,
            target_guid,
            relation_type,
        }
    }
}

/// 空间关系管理器
#[derive(Debug, Clone)]
pub struct SpatialRelationManager {
    /// 所有空间关系
    relations: Vec<SpatialRelation>,
}

impl SpatialRelationManager {
    /// 创建新的空间关系管理器
    pub fn new() -> Self {
        Self {
            relations: Vec::new(),
        }
    }

    /// 添加空间关系
    pub fn add_relation(&mut self, relation: SpatialRelation) {
        self.relations.push(relation);
    }

    /// 查询源实体的所有关系
    pub fn find_relations_from(&self, source_guid: &str) -> Vec<&SpatialRelation> {
        self.relations
            .iter()
            .filter(|r| r.source_guid == source_guid)
            .collect()
    }

    /// 查询目标实体的所有关系
    pub fn find_relations_to(&self, target_guid: &str) -> Vec<&SpatialRelation> {
        self.relations
            .iter()
            .filter(|r| r.target_guid == target_guid)
            .collect()
    }

    /// 查询特定类型的关系
    pub fn find_relations_by_type(
        &self,
        relation_type: SpatialRelationType,
    ) -> Vec<&SpatialRelation> {
        self.relations
            .iter()
            .filter(|r| r.relation_type == relation_type)
            .collect()
    }

    /// 检查两个实体是否有关系
    pub fn has_relation(&self, source_guid: &str, target_guid: &str) -> bool {
        self.relations
            .iter()
            .any(|r| r.source_guid == source_guid && r.target_guid == target_guid)
    }

    /// 获取所有关系数量
    pub fn relation_count(&self) -> usize {
        self.relations.len()
    }
}

impl Default for SpatialRelationManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 包围盒（用于空间关系计算）
#[derive(Debug, Clone, Copy)]
pub struct BoundingBox {
    /// 最小点
    pub min: XYZ<f64>,
    /// 最大点
    pub max: XYZ<f64>,
}

impl BoundingBox {
    /// 创建新的包围盒
    pub fn new(min: XYZ<f64>, max: XYZ<f64>) -> Self {
        Self { min, max }
    }

    /// 从中心点和尺寸创建包围盒
    pub fn from_center_size(center: XYZ<f64>, size: XYZ<f64>) -> Self {
        let half_size = size * 0.5;
        Self {
            min: center - half_size,
            max: center + half_size,
        }
    }

    /// 计算包围盒体积
    pub fn volume(&self) -> f64 {
        let size = self.max - self.min;
        size.x * size.y * size.z
    }

    /// 检查点是否在包围盒内
    pub fn contains_point(&self, point: XYZ<f64>) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }

    /// 检查是否与另一个包围盒相交
    pub fn intersects(&self, other: &BoundingBox) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }

    /// 检查是否包含另一个包围盒
    pub fn contains_box(&self, other: &BoundingBox) -> bool {
        self.min.x <= other.min.x
            && self.max.x >= other.max.x
            && self.min.y <= other.min.y
            && self.max.y >= other.max.y
            && self.min.z <= other.min.z
            && self.max.z >= other.max.z
    }

    /// 计算与另一个包围盒的距离
    pub fn distance_to(&self, other: &BoundingBox) -> f64 {
        let mut dx = 0.0;
        let mut dy = 0.0;
        let mut dz = 0.0;

        if other.max.x < self.min.x {
            dx = self.min.x - other.max.x;
        } else if other.min.x > self.max.x {
            dx = other.min.x - self.max.x;
        }

        if other.max.y < self.min.y {
            dy = self.min.y - other.max.y;
        } else if other.min.y > self.max.y {
            dy = other.min.y - self.max.y;
        }

        if other.max.z < self.min.z {
            dz = self.min.z - other.max.z;
        } else if other.min.z > self.max.z {
            dz = other.min.z - self.max.z;
        }

        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate alloc;
    use alloc::string::ToString;

    #[test]
    fn test_spatial_relation() {
        let relation = SpatialRelation::new(
            "wall-001".to_string(),
            "door-001".to_string(),
            SpatialRelationType::Contains,
        );

        assert_eq!(relation.source_guid, "wall-001");
        assert_eq!(relation.target_guid, "door-001");
        assert_eq!(relation.relation_type, SpatialRelationType::Contains);
    }

    #[test]
    fn test_spatial_relation_manager() {
        let mut manager = SpatialRelationManager::new();

        manager.add_relation(SpatialRelation::new(
            "wall-001".to_string(),
            "door-001".to_string(),
            SpatialRelationType::Contains,
        ));

        manager.add_relation(SpatialRelation::new(
            "wall-001".to_string(),
            "window-001".to_string(),
            SpatialRelationType::Contains,
        ));

        manager.add_relation(SpatialRelation::new(
            "beam-001".to_string(),
            "column-001".to_string(),
            SpatialRelationType::SupportedBy,
        ));

        assert_eq!(manager.relation_count(), 3);
        assert_eq!(manager.find_relations_from("wall-001").len(), 2);
        assert_eq!(manager.find_relations_to("door-001").len(), 1);
        assert!(manager.has_relation("wall-001", "door-001"));
        assert!(!manager.has_relation("door-001", "wall-001"));
    }

    #[test]
    fn test_bounding_box_volume() {
        let bbox = BoundingBox::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 3.0, 4.0));

        assert_eq!(bbox.volume(), 24.0); // 2 * 3 * 4
    }

    #[test]
    fn test_bounding_box_contains_point() {
        let bbox = BoundingBox::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0));

        assert!(bbox.contains_point(XYZ::new(1.0, 1.0, 1.0)));
        assert!(bbox.contains_point(XYZ::new(0.0, 0.0, 0.0)));
        assert!(bbox.contains_point(XYZ::new(2.0, 2.0, 2.0)));
        assert!(!bbox.contains_point(XYZ::new(3.0, 1.0, 1.0)));
        assert!(!bbox.contains_point(XYZ::new(-1.0, 1.0, 1.0)));
    }

    #[test]
    fn test_bounding_box_intersects() {
        let bbox1 = BoundingBox::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0));

        let bbox2 = BoundingBox::new(XYZ::new(1.0, 1.0, 1.0), XYZ::new(3.0, 3.0, 3.0));

        let bbox3 = BoundingBox::new(XYZ::new(3.0, 3.0, 3.0), XYZ::new(5.0, 5.0, 5.0));

        assert!(bbox1.intersects(&bbox2));
        assert!(bbox2.intersects(&bbox1));
        assert!(!bbox1.intersects(&bbox3));
        assert!(!bbox3.intersects(&bbox1));
    }

    #[test]
    fn test_bounding_box_contains_box() {
        let bbox1 = BoundingBox::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(4.0, 4.0, 4.0));

        let bbox2 = BoundingBox::new(XYZ::new(1.0, 1.0, 1.0), XYZ::new(3.0, 3.0, 3.0));

        let bbox3 = BoundingBox::new(XYZ::new(2.0, 2.0, 2.0), XYZ::new(5.0, 5.0, 5.0));

        assert!(bbox1.contains_box(&bbox2));
        assert!(!bbox2.contains_box(&bbox1));
        assert!(!bbox1.contains_box(&bbox3));
    }

    #[test]
    fn test_bounding_box_distance() {
        let bbox1 = BoundingBox::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

        let bbox2 = BoundingBox::new(XYZ::new(2.0, 0.0, 0.0), XYZ::new(3.0, 1.0, 1.0));

        let bbox3 = BoundingBox::new(XYZ::new(0.5, 0.5, 0.5), XYZ::new(0.8, 0.8, 0.8));

        assert_eq!(bbox1.distance_to(&bbox2), 1.0);
        assert_eq!(bbox1.distance_to(&bbox3), 0.0); // 相交
    }

    #[test]
    fn test_bounding_box_from_center_size() {
        let bbox = BoundingBox::from_center_size(XYZ::new(1.0, 1.0, 1.0), XYZ::new(2.0, 2.0, 2.0));

        assert_eq!(bbox.min, XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(bbox.max, XYZ::new(2.0, 2.0, 2.0));
    }
}
