//! 零件实例管理
//!
//! 提供零件实例的定义和管理，支持：
//! - 零件引用（多个实例共享同一零件定义）
//! - 实例变换（位姿）
//! - 显示状态（可见性、颜色、透明度）
//! - 实例属性（固定、压缩、隐藏）

extern crate alloc;
use alloc::string::String;
use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

/// 组件 ID（唯一标识一个零件实例）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ComponentId(pub u64);

impl ComponentId {
    /// 创建新的组件 ID
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    /// 获取原始 ID
    pub fn raw(&self) -> u64 {
        self.0
    }
}

/// 零件实例
///
/// 表示装配体中的一个零件实例，可以有多个实例引用同一个零件定义
#[derive(Debug, Clone)]
pub struct ComponentInstance {
    /// 组件 ID（唯一标识）
    pub id: ComponentId,

    /// 组件名称（用户可见）
    pub name: String,

    /// 引用的零件 ID
    pub part_id: super::PartId,

    /// 组件变换（相对于父装配体的位姿）
    pub transform: CoordinateSystem,

    /// 组件状态
    pub state: ComponentState,

    /// 显示状态
    pub display: DisplayState,

    /// 是否固定（固定的组件不参与求解）
    pub is_fixed: bool,

    /// 是否压缩（压缩的组件不参与计算和显示）
    pub is_suppressed: bool,

    /// 是否隐藏（隐藏的组件不显示但参与计算）
    pub is_hidden: bool,

    /// 是否为参考组件（仅用于参考，不参与装配）
    pub is_reference: bool,

    /// 自由度（求解后更新）
    pub degrees_of_freedom: usize,

    /// 质量（kg）
    pub mass: Option<f32>,

    /// 质心（相对于组件坐标系）
    pub center_of_mass: Option<XYZ<f32>>,

    /// 惯性矩阵（相对于质心）
    pub inertia_tensor: Option<[f32; 9]>,

    /// 用户自定义属性
    pub properties: alloc::collections::BTreeMap<String, String>,
}

impl ComponentInstance {
    /// 创建新的零件实例
    ///
    /// # Arguments
    ///
    /// * `id` - 组件 ID
    /// * `name` - 组件名称
    /// * `part_id` - 引用的零件 ID
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_cad::assembly::{ComponentInstance, ComponentId, PartId};
    ///
    /// let component = ComponentInstance::new(
    ///     ComponentId::new(1),
    ///     "底座-1",
    ///     PartId::new(100),
    /// );
    /// ```
    pub fn new(id: ComponentId, name: impl Into<String>, part_id: super::PartId) -> Self {
        Self {
            id,
            name: name.into(),
            part_id,
            transform: CoordinateSystem::identity(),
            state: ComponentState::Unresolved,
            display: DisplayState::default(),
            is_fixed: false,
            is_suppressed: false,
            is_hidden: false,
            is_reference: false,
            degrees_of_freedom: 6, // 默认 6 自由度（未约束）
            mass: None,
            center_of_mass: None,
            inertia_tensor: None,
            properties: alloc::collections::BTreeMap::new(),
        }
    }

    /// 创建固定的零件实例
    pub fn new_fixed(id: ComponentId, name: impl Into<String>, part_id: super::PartId) -> Self {
        let mut component = Self::new(id, name, part_id);
        component.is_fixed = true;
        component.degrees_of_freedom = 0;
        component
    }

    /// 设置变换
    pub fn with_transform(mut self, transform: CoordinateSystem) -> Self {
        self.transform = transform;
        self
    }

    /// 设置为固定
    pub fn fix(&mut self) {
        self.is_fixed = true;
        self.degrees_of_freedom = 0;
    }

    /// 取消固定
    pub fn unfix(&mut self) {
        self.is_fixed = false;
        self.degrees_of_freedom = 6;
    }

    /// 压缩组件
    pub fn suppress(&mut self) {
        self.is_suppressed = true;
    }

    /// 取消压缩
    pub fn unsuppress(&mut self) {
        self.is_suppressed = false;
    }

    /// 隐藏组件
    pub fn hide(&mut self) {
        self.is_hidden = true;
    }

    /// 显示组件
    pub fn show(&mut self) {
        self.is_hidden = false;
    }

    /// 检查组件是否可见
    pub fn is_visible(&self) -> bool {
        !self.is_suppressed && !self.is_hidden
    }

    /// 检查组件是否参与求解
    pub fn participates_in_solve(&self) -> bool {
        !self.is_suppressed && !self.is_fixed && !self.is_reference
    }

    /// 获取世界坐标系变换（相对于根装配体）
    ///
    /// 需要传入父装配体的世界变换
    pub fn world_transform(&self, parent_world_transform: &CoordinateSystem) -> CoordinateSystem {
        parent_world_transform.compose(&self.transform)
    }

    /// 设置质量属性
    pub fn set_mass_properties(
        &mut self,
        mass: f32,
        center_of_mass: XYZ<f32>,
        inertia_tensor: [f32; 9],
    ) {
        self.mass = Some(mass);
        self.center_of_mass = Some(center_of_mass);
        self.inertia_tensor = Some(inertia_tensor);
    }

    /// 添加自定义属性
    pub fn add_property(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.properties.insert(key.into(), value.into());
    }

    /// 获取自定义属性
    pub fn get_property(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(|s| s.as_str())
    }
}

/// 组件状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentState {
    /// 未求解（初始状态）
    Unresolved,
    /// 已求解（位姿已确定）
    Resolved,
    /// 欠约束（自由度 > 0）
    UnderConstrained,
    /// 过约束（冲突）
    OverConstrained,
    /// 求解失败
    SolveFailed,
}

/// 显示状态
#[derive(Debug, Clone)]
pub struct DisplayState {
    /// 颜色（RGB，0.0-1.0）
    pub color: Option<[f32; 3]>,

    /// 透明度（0.0 = 完全透明，1.0 = 完全不透明）
    pub transparency: f32,

    /// 显示模式
    pub display_mode: DisplayMode,

    /// 是否显示边线
    pub show_edges: bool,

    /// 边线颜色
    pub edge_color: Option<[f32; 3]>,

    /// 边线宽度
    pub edge_width: f32,
}

impl Default for DisplayState {
    fn default() -> Self {
        Self {
            color: None, // 使用零件默认颜色
            transparency: 1.0,
            display_mode: DisplayMode::Shaded,
            show_edges: true,
            edge_color: Some([0.0, 0.0, 0.0]), // 黑色边线
            edge_width: 1.0,
        }
    }
}

/// 显示模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum DisplayMode {
    /// 着色（默认）
    Shaded,
    /// 线框
    Wireframe,
    /// 着色+边线
    ShadedWithEdges,
    /// 隐藏线
    HiddenLine,
    /// 透明
    Transparent,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_component_creation() {
        let component = ComponentInstance::new(
            ComponentId::new(1),
            "测试组件",
            super::super::PartId::new(100),
        );

        assert_eq!(component.id, ComponentId::new(1));
        assert_eq!(component.name, "测试组件");
        assert_eq!(component.part_id, super::super::PartId::new(100));
        assert!(!component.is_fixed);
        assert_eq!(component.degrees_of_freedom, 6);
    }

    #[test]
    fn test_fixed_component() {
        let mut component = ComponentInstance::new(
            ComponentId::new(1),
            "固定组件",
            super::super::PartId::new(100),
        );

        component.fix();
        assert!(component.is_fixed);
        assert_eq!(component.degrees_of_freedom, 0);

        component.unfix();
        assert!(!component.is_fixed);
        assert_eq!(component.degrees_of_freedom, 6);
    }

    #[test]
    fn test_component_visibility() {
        let mut component = ComponentInstance::new(
            ComponentId::new(1),
            "可见性测试",
            super::super::PartId::new(100),
        );

        assert!(component.is_visible());

        component.hide();
        assert!(!component.is_visible());

        component.show();
        assert!(component.is_visible());

        component.suppress();
        assert!(!component.is_visible());
    }

    #[test]
    fn test_component_properties() {
        let mut component = ComponentInstance::new(
            ComponentId::new(1),
            "属性测试",
            super::super::PartId::new(100),
        );

        component.add_property("材料", "钢");
        component.add_property("供应商", "ABC公司");

        assert_eq!(component.get_property("材料"), Some("钢"));
        assert_eq!(component.get_property("供应商"), Some("ABC公司"));
        assert_eq!(component.get_property("不存在"), None);
    }

    #[test]
    fn test_world_transform() {
        let component = ComponentInstance::new(
            ComponentId::new(1),
            "变换测试",
            super::super::PartId::new(100),
        )
        .with_transform(CoordinateSystem::identity().translated(XYZ::new(10.0, 0.0, 0.0)));

        let parent_transform = CoordinateSystem::identity().translated(XYZ::new(0.0, 20.0, 0.0));
        let world_transform = component.world_transform(&parent_transform);

        let origin = world_transform.origin;
        assert!((origin.x - 10.0).abs() < 1e-6);
        assert!((origin.y - 20.0).abs() < 1e-6);
        assert!((origin.z - 0.0).abs() < 1e-6);
    }
}
