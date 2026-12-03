//! 装配配置系统
//!
//! 提供多配置管理

extern crate alloc;
use super::{ComponentId, MateId};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// 配置 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConfigurationId(pub u64);

impl ConfigurationId {
    /// 创建新的配置 ID
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    /// 获取原始 ID
    pub fn raw(&self) -> u64 {
        self.0
    }
}

/// 配置参数值
#[derive(Debug, Clone)]
pub enum ParameterValue {
    /// 浮点数
    Float(f32),
    /// 整数
    Integer(i32),
    /// 布尔值
    Boolean(bool),
    /// 字符串
    String(String),
}

/// 配置
#[derive(Debug, Clone)]
pub struct Configuration {
    /// 配置 ID
    pub id: ConfigurationId,
    /// 配置名称
    pub name: String,
    /// 配置描述
    pub description: Option<String>,
    /// 配置参数（参数名 -> 参数值）
    pub parameters: BTreeMap<String, ParameterValue>,
    /// 抑制的组件列表
    pub suppressed_components: Vec<ComponentId>,
    /// 抑制的配合列表
    pub suppressed_mates: Vec<MateId>,
    /// 是否为默认配置
    pub is_default: bool,
}

impl Configuration {
    /// 创建新配置
    pub fn new(id: ConfigurationId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            description: None,
            parameters: BTreeMap::new(),
            suppressed_components: Vec::new(),
            suppressed_mates: Vec::new(),
            is_default: false,
        }
    }

    /// 设置参数值
    pub fn set_parameter(&mut self, name: impl Into<String>, value: ParameterValue) {
        self.parameters.insert(name.into(), value);
    }

    /// 获取参数值
    pub fn get_parameter(&self, name: &str) -> Option<&ParameterValue> {
        self.parameters.get(name)
    }

    /// 抑制组件
    pub fn suppress_component(&mut self, component_id: ComponentId) {
        if !self.suppressed_components.contains(&component_id) {
            self.suppressed_components.push(component_id);
        }
    }

    /// 取消抑制组件
    pub fn unsuppress_component(&mut self, component_id: ComponentId) {
        self.suppressed_components.retain(|&id| id != component_id);
    }

    /// 检查组件是否被抑制
    pub fn is_component_suppressed(&self, component_id: ComponentId) -> bool {
        self.suppressed_components.contains(&component_id)
    }

    /// 抑制配合
    pub fn suppress_mate(&mut self, mate_id: MateId) {
        if !self.suppressed_mates.contains(&mate_id) {
            self.suppressed_mates.push(mate_id);
        }
    }

    /// 取消抑制配合
    pub fn unsuppress_mate(&mut self, mate_id: MateId) {
        self.suppressed_mates.retain(|&id| id != mate_id);
    }

    /// 检查配合是否被抑制
    pub fn is_mate_suppressed(&self, mate_id: MateId) -> bool {
        self.suppressed_mates.contains(&mate_id)
    }
}

/// 设计表单元格值
#[derive(Debug, Clone)]
pub enum CellValue {
    /// 浮点数
    Float(f32),
    /// 整数
    Integer(i32),
    /// 字符串
    String(String),
    /// 空值
    Empty,
}

/// 设计表
#[derive(Debug, Clone)]
pub struct DesignTable {
    /// 表名称
    pub name: String,
    /// 列名（参数名）
    pub columns: Vec<String>,
    /// 行数据（每行对应一个配置）
    pub rows: Vec<Vec<CellValue>>,
    /// 配置名称列索引
    pub config_name_column: usize,
}

impl DesignTable {
    /// 创建新的设计表
    pub fn new(name: impl Into<String>, columns: Vec<String>) -> Self {
        Self {
            name: name.into(),
            columns,
            rows: Vec::new(),
            config_name_column: 0,
        }
    }

    /// 添加行
    pub fn add_row(&mut self, row: Vec<CellValue>) {
        if row.len() == self.columns.len() {
            self.rows.push(row);
        }
    }

    /// 获取行数
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// 获取列数
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// 获取单元格值
    pub fn get_cell(&self, row: usize, col: usize) -> Option<&CellValue> {
        self.rows.get(row).and_then(|r| r.get(col))
    }
}

/// 显示状态（组件可见性和外观）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisplayState {
    /// 正常显示
    Normal,
    /// 隐藏
    Hidden,
    /// 半透明
    Transparent,
    /// 线框模式
    Wireframe,
}

/// 组件外观
#[derive(Debug, Clone)]
pub struct ComponentAppearance {
    /// 颜色 (RGB)
    pub color: Option<(f32, f32, f32)>,
    /// 透明度 (0.0 = 完全透明, 1.0 = 完全不透明)
    pub opacity: f32,
    /// 材质名称
    pub material: Option<String>,
}

impl Default for ComponentAppearance {
    fn default() -> Self {
        Self {
            color: None,
            opacity: 1.0,
            material: None,
        }
    }
}

/// 显示状态配置
#[derive(Debug, Clone)]
pub struct DisplayStateConfig {
    /// 配置名称
    pub name: String,
    /// 组件显示状态（组件ID -> 显示状态）
    pub component_states: BTreeMap<ComponentId, DisplayState>,
    /// 组件外观（组件ID -> 外观）
    pub component_appearances: BTreeMap<ComponentId, ComponentAppearance>,
}

impl DisplayStateConfig {
    /// 创建新的显示状态配置
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            component_states: BTreeMap::new(),
            component_appearances: BTreeMap::new(),
        }
    }

    /// 设置组件显示状态
    pub fn set_component_state(&mut self, component_id: ComponentId, state: DisplayState) {
        self.component_states.insert(component_id, state);
    }

    /// 获取组件显示状态
    pub fn get_component_state(&self, component_id: ComponentId) -> DisplayState {
        self.component_states
            .get(&component_id)
            .copied()
            .unwrap_or(DisplayState::Normal)
    }

    /// 设置组件外观
    pub fn set_component_appearance(
        &mut self,
        component_id: ComponentId,
        appearance: ComponentAppearance,
    ) {
        self.component_appearances.insert(component_id, appearance);
    }

    /// 获取组件外观
    pub fn get_component_appearance(
        &self,
        component_id: ComponentId,
    ) -> Option<&ComponentAppearance> {
        self.component_appearances.get(&component_id)
    }
}

/// 变体管理器
pub struct VariantManager {
    /// 变体列表
    #[allow(dead_code)]
    variants: BTreeMap<String, Variant>,
}

impl VariantManager {
    /// 创建新的变体管理器
    pub fn new() -> Self {
        Self {
            variants: BTreeMap::new(),
        }
    }
}

impl Default for VariantManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 变体
#[derive(Debug, Clone)]
pub struct Variant {
    /// 变体名称
    pub name: String,
    /// 变体描述
    pub description: Option<String>,
    /// 变体参数（参数名 -> 参数值）
    pub parameters: BTreeMap<String, ParameterValue>,
    /// 包含的组件列表
    pub included_components: Vec<ComponentId>,
    /// 排除的组件列表
    pub excluded_components: Vec<ComponentId>,
}

impl Variant {
    /// 创建新变体
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            parameters: BTreeMap::new(),
            included_components: Vec::new(),
            excluded_components: Vec::new(),
        }
    }

    /// 设置参数
    pub fn set_parameter(&mut self, name: impl Into<String>, value: ParameterValue) {
        self.parameters.insert(name.into(), value);
    }

    /// 包含组件
    pub fn include_component(&mut self, component_id: ComponentId) {
        if !self.included_components.contains(&component_id) {
            self.included_components.push(component_id);
        }
        self.excluded_components.retain(|&id| id != component_id);
    }

    /// 排除组件
    pub fn exclude_component(&mut self, component_id: ComponentId) {
        if !self.excluded_components.contains(&component_id) {
            self.excluded_components.push(component_id);
        }
        self.included_components.retain(|&id| id != component_id);
    }

    /// 检查组件是否包含在变体中
    pub fn is_component_included(&self, component_id: ComponentId) -> bool {
        if !self.excluded_components.is_empty() {
            !self.excluded_components.contains(&component_id)
        } else if !self.included_components.is_empty() {
            self.included_components.contains(&component_id)
        } else {
            true // 默认包含所有组件
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_configuration_creation() {
        let config_id = ConfigurationId::new(1);
        let config = Configuration::new(config_id, "Config1");
        assert_eq!(config.name, "Config1");
        assert_eq!(config.id, config_id);
        assert!(!config.is_default);
    }

    #[test]
    fn test_configuration_parameters() {
        let config_id = ConfigurationId::new(1);
        let mut config = Configuration::new(config_id, "Config1");
        config.set_parameter("length", ParameterValue::Float(100.0));

        assert!(matches!(
            config.get_parameter("length"),
            Some(ParameterValue::Float(100.0))
        ));
    }

    #[test]
    fn test_configuration_component_suppression() {
        let config_id = ConfigurationId::new(1);
        let mut config = Configuration::new(config_id, "Config1");
        let comp_id = ComponentId::new(1);

        assert!(!config.is_component_suppressed(comp_id));
        config.suppress_component(comp_id);
        assert!(config.is_component_suppressed(comp_id));
        config.unsuppress_component(comp_id);
        assert!(!config.is_component_suppressed(comp_id));
    }

    #[test]
    fn test_design_table_creation() {
        let columns = vec!["Config".to_string(), "Length".to_string()];
        let table = DesignTable::new("Table1", columns.clone());
        assert_eq!(table.name, "Table1");
        assert_eq!(table.columns, columns);
    }

    #[test]
    fn test_design_table_add_row() {
        let columns = vec!["Length".to_string()];
        let mut table = DesignTable::new("Table1", columns);
        let row = vec![CellValue::Float(100.0)];
        table.add_row(row);
        assert_eq!(table.rows.len(), 1);
    }

    #[test]
    fn test_display_state_creation() {
        let state = DisplayStateConfig::new("State1");
        assert_eq!(state.name, "State1");
    }

    #[test]
    fn test_display_state_set_component_state() {
        let mut state = DisplayStateConfig::new("State1");
        let comp_id = ComponentId::new(1);
        state.set_component_state(comp_id, DisplayState::Hidden);
        assert_eq!(state.get_component_state(comp_id), DisplayState::Hidden);
    }

    #[test]
    fn test_variant_creation() {
        let variant = Variant::new("Variant1");
        assert_eq!(variant.name, "Variant1");
    }

    #[test]
    fn test_variant_parameters() {
        let mut variant = Variant::new("Variant1");
        variant.set_parameter("length", ParameterValue::Float(200.0));
        assert!(matches!(
            variant.parameters.get("length"),
            Some(ParameterValue::Float(200.0))
        ));
    }

    #[test]
    fn test_variant_component_inclusion() {
        let mut variant = Variant::new("Variant1");
        let comp_id = ComponentId::new(1);

        assert!(variant.is_component_included(comp_id));
        variant.exclude_component(comp_id);
        assert!(!variant.is_component_included(comp_id));
        variant.include_component(comp_id);
        assert!(variant.is_component_included(comp_id));
    }
}
