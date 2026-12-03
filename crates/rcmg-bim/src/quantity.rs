//! 工程量计算
//!
//! 提供建筑构件的工程量计算功能（体积、面积、长度等）。

use alloc::string::String;
use alloc::vec::Vec;

/// 工程量类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityType {
    /// 体积（立方米）
    Volume,
    /// 面积（平方米）
    Area,
    /// 长度（米）
    Length,
    /// 数量（个）
    Count,
}

/// 工程量项
#[derive(Debug, Clone)]
pub struct QuantityItem {
    /// 构件 GUID
    pub guid: String,
    /// 构件名称
    pub name: String,
    /// 工程量类型
    pub quantity_type: QuantityType,
    /// 工程量值
    pub value: f64,
    /// 单位
    pub unit: String,
}

impl QuantityItem {
    /// 创建新的工程量项
    pub fn new(
        guid: String,
        name: String,
        quantity_type: QuantityType,
        value: f64,
        unit: String,
    ) -> Self {
        Self {
            guid,
            name,
            quantity_type,
            value,
            unit,
        }
    }

    /// 创建体积工程量
    pub fn volume(guid: String, name: String, value: f64) -> Self {
        Self::new(guid, name, QuantityType::Volume, value, "m³".into())
    }

    /// 创建面积工程量
    pub fn area(guid: String, name: String, value: f64) -> Self {
        Self::new(guid, name, QuantityType::Area, value, "m²".into())
    }

    /// 创建长度工程量
    pub fn length(guid: String, name: String, value: f64) -> Self {
        Self::new(guid, name, QuantityType::Length, value, "m".into())
    }

    /// 创建数量工程量
    pub fn count(guid: String, name: String, value: f64) -> Self {
        Self::new(guid, name, QuantityType::Count, value, "个".into())
    }
}

/// 工程量汇总
#[derive(Debug, Clone)]
pub struct QuantitySummary {
    /// 所有工程量项
    items: Vec<QuantityItem>,
}

impl QuantitySummary {
    /// 创建新的工程量汇总
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// 添加工程量项
    pub fn add_item(&mut self, item: QuantityItem) {
        self.items.push(item);
    }

    /// 获取所有工程量项
    pub fn items(&self) -> &[QuantityItem] {
        &self.items
    }

    /// 按类型筛选工程量项
    pub fn filter_by_type(&self, quantity_type: QuantityType) -> Vec<&QuantityItem> {
        self.items
            .iter()
            .filter(|item| item.quantity_type == quantity_type)
            .collect()
    }

    /// 计算特定类型的总量
    pub fn total_by_type(&self, quantity_type: QuantityType) -> f64 {
        self.items
            .iter()
            .filter(|item| item.quantity_type == quantity_type)
            .map(|item| item.value)
            .sum()
    }

    /// 获取工程量项数量
    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    /// 计算总体积
    pub fn total_volume(&self) -> f64 {
        self.total_by_type(QuantityType::Volume)
    }

    /// 计算总面积
    pub fn total_area(&self) -> f64 {
        self.total_by_type(QuantityType::Area)
    }

    /// 计算总长度
    pub fn total_length(&self) -> f64 {
        self.total_by_type(QuantityType::Length)
    }

    /// 计算总数量
    pub fn total_count(&self) -> f64 {
        self.total_by_type(QuantityType::Count)
    }
}

impl Default for QuantitySummary {
    fn default() -> Self {
        Self::new()
    }
}

/// 材料用量计算器
#[derive(Debug, Clone)]
pub struct MaterialCalculator {
    /// 材料密度（kg/m³）
    density: f64,
    /// 损耗率（0.0-1.0）
    waste_rate: f64,
}

impl MaterialCalculator {
    /// 创建新的材料用量计算器
    pub fn new(density: f64, waste_rate: f64) -> Self {
        Self {
            density,
            waste_rate,
        }
    }

    /// 根据体积计算材料重量（考虑损耗）
    pub fn calculate_weight(&self, volume: f64) -> f64 {
        volume * self.density * (1.0 + self.waste_rate)
    }

    /// 根据重量计算材料体积（考虑损耗）
    pub fn calculate_volume(&self, weight: f64) -> f64 {
        weight / (self.density * (1.0 + self.waste_rate))
    }

    /// 设置密度
    pub fn set_density(&mut self, density: f64) {
        self.density = density;
    }

    /// 设置损耗率
    pub fn set_waste_rate(&mut self, waste_rate: f64) {
        self.waste_rate = waste_rate;
    }

    /// 获取密度
    pub fn density(&self) -> f64 {
        self.density
    }

    /// 获取损耗率
    pub fn waste_rate(&self) -> f64 {
        self.waste_rate
    }
}

/// 常用材料密度（kg/m³）
pub mod material_density {
    /// 混凝土
    pub const CONCRETE: f64 = 2400.0;
    /// 钢材
    pub const STEEL: f64 = 7850.0;
    /// 木材
    pub const WOOD: f64 = 600.0;
    /// 砖
    pub const BRICK: f64 = 1800.0;
    /// 玻璃
    pub const GLASS: f64 = 2500.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate alloc;
    use alloc::string::ToString;

    #[test]
    fn test_quantity_item() {
        let item = QuantityItem::volume("wall-001".to_string(), "外墙".to_string(), 3.0);

        assert_eq!(item.quantity_type, QuantityType::Volume);
        assert_eq!(item.value, 3.0);
        assert_eq!(item.unit, "m³");
    }

    #[test]
    fn test_quantity_summary() {
        let mut summary = QuantitySummary::new();

        summary.add_item(QuantityItem::volume(
            "wall-001".to_string(),
            "墙1".to_string(),
            3.0,
        ));
        summary.add_item(QuantityItem::volume(
            "wall-002".to_string(),
            "墙2".to_string(),
            2.5,
        ));
        summary.add_item(QuantityItem::area(
            "slab-001".to_string(),
            "楼板".to_string(),
            80.0,
        ));
        summary.add_item(QuantityItem::count(
            "door-001".to_string(),
            "门".to_string(),
            5.0,
        ));

        assert_eq!(summary.item_count(), 4);
        assert_eq!(summary.total_volume(), 5.5);
        assert_eq!(summary.total_area(), 80.0);
        assert_eq!(summary.total_count(), 5.0);
    }

    #[test]
    fn test_quantity_filter() {
        let mut summary = QuantitySummary::new();

        summary.add_item(QuantityItem::volume(
            "wall-001".to_string(),
            "墙1".to_string(),
            3.0,
        ));
        summary.add_item(QuantityItem::volume(
            "wall-002".to_string(),
            "墙2".to_string(),
            2.5,
        ));
        summary.add_item(QuantityItem::area(
            "slab-001".to_string(),
            "楼板".to_string(),
            80.0,
        ));

        let volumes = summary.filter_by_type(QuantityType::Volume);
        assert_eq!(volumes.len(), 2);

        let areas = summary.filter_by_type(QuantityType::Area);
        assert_eq!(areas.len(), 1);
    }

    #[test]
    fn test_material_calculator() {
        let calc = MaterialCalculator::new(material_density::CONCRETE, 0.05);

        // 1 立方米混凝土，密度 2400 kg/m³，损耗率 5%
        let weight = calc.calculate_weight(1.0);
        assert_eq!(weight, 2520.0); // 2400 * 1.05

        let volume = calc.calculate_volume(2520.0);
        assert_eq!(volume, 1.0);
    }

    #[test]
    fn test_material_calculator_steel() {
        let calc = MaterialCalculator::new(material_density::STEEL, 0.03);

        // 0.5 立方米钢材，密度 7850 kg/m³，损耗率 3%
        let weight = calc.calculate_weight(0.5);
        assert_eq!(weight, 4042.75); // 0.5 * 7850 * 1.03
    }

    #[test]
    fn test_material_density_constants() {
        assert_eq!(material_density::CONCRETE, 2400.0);
        assert_eq!(material_density::STEEL, 7850.0);
        assert_eq!(material_density::WOOD, 600.0);
        assert_eq!(material_density::BRICK, 1800.0);
        assert_eq!(material_density::GLASS, 2500.0);
    }
}
