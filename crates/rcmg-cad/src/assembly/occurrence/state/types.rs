use alloc::collections::BTreeMap;
use alloc::string::String;
use rcmg_geometry::CoordinateSystem;

use super::super::OccurrencePath;
use crate::assembly::component::{ComponentId, DisplayMode};
use crate::assembly::configuration::ConfigurationId;

/// occurrence 是否参与装配计算。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OccurrenceSuppression {
    /// 正常参与计算。
    #[default]
    Active,
    /// 被配置抑制，不参与求解、BOM 和显示。
    Suppressed,
}

/// occurrence 的显隐状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OccurrenceVisibility {
    /// 正常显示。
    #[default]
    Visible,
    /// 隐藏但仍参与装配计算。
    Hidden,
}

/// occurrence 外观覆写。
#[derive(Debug, Clone)]
pub struct OccurrenceAppearance {
    /// 线性色彩空间 RGB；`None` 表示继承定义外观。
    pub color: Option<[f32; 3]>,
    /// 不透明度，范围为 `[0, 1]`。
    pub opacity: f32,
    /// 可选材料名称。
    pub material: Option<String>,
    /// 视口显示模式。
    pub display_mode: DisplayMode,
    /// 是否显示边线。
    pub show_edges: bool,
    /// 可选边线颜色。
    pub edge_color: Option<[f32; 3]>,
    /// 屏幕空间边线宽度。
    pub edge_width: f32,
}

impl Default for OccurrenceAppearance {
    fn default() -> Self {
        Self {
            color: None,
            opacity: 1.0,
            material: None,
            display_mode: DisplayMode::Shaded,
            show_edges: true,
            edge_color: Some([0.0, 0.0, 0.0]),
            edge_width: 1.0,
        }
    }
}

/// 一个分层 occurrence 覆写。
///
/// `None` 表示继承更低优先级层。属性值为 `None` 时显式删除低层属性。
#[derive(Debug, Clone, Default)]
pub struct OccurrenceOverride {
    /// 用户可见名称覆写。
    pub name: Option<String>,
    /// 相对拥有者装配定义的局部位姿覆写。
    pub local_transform: Option<CoordinateSystem>,
    /// 抑制状态覆写。
    pub suppression: Option<OccurrenceSuppression>,
    /// 显隐状态覆写。
    pub visibility: Option<OccurrenceVisibility>,
    /// 固定状态覆写。
    pub fixed: Option<bool>,
    /// 参考件状态覆写。
    pub reference: Option<bool>,
    /// 外观覆写。
    pub appearance: Option<OccurrenceAppearance>,
    /// 用户属性覆写或删除标记。
    pub properties: BTreeMap<String, Option<String>>,
}

/// occurrence 状态键。
///
/// 定义键作用于共享装配定义中的 occurrence；路径键只作用于一次具体展开。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OccurrenceStateKey {
    /// 共享定义中的 occurrence 默认状态。
    Definition(ComponentId),
    /// 根装配展开后的具体实例路径。
    Path(OccurrencePath),
}

/// 覆写写入的目标层。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OccurrenceOverrideScope {
    /// occurrence 的基础实例状态。
    Base,
    /// 指定配置中的状态。
    Configuration(ConfigurationId),
    /// 当前编辑会话的临时状态，优先级最高且不属于持久配置。
    Session,
}

/// 完成所有层级解析后的 occurrence 状态。
#[derive(Debug, Clone)]
pub struct ResolvedOccurrenceState {
    /// occurrence 身份。
    pub occurrence_id: ComponentId,
    /// 用户可见名称。
    pub name: Option<String>,
    /// 局部位姿。
    pub local_transform: CoordinateSystem,
    /// 抑制状态。
    pub suppression: OccurrenceSuppression,
    /// 显隐状态。
    pub visibility: OccurrenceVisibility,
    /// 是否固定。
    pub fixed: bool,
    /// 是否为参考件。
    pub reference: bool,
    /// 有效外观。
    pub appearance: OccurrenceAppearance,
    /// 合并后的用户属性。
    pub properties: BTreeMap<String, String>,
}

impl ResolvedOccurrenceState {
    pub(super) fn new(occurrence_id: ComponentId) -> Self {
        Self {
            occurrence_id,
            name: None,
            local_transform: CoordinateSystem::identity(),
            suppression: OccurrenceSuppression::Active,
            visibility: OccurrenceVisibility::Visible,
            fixed: false,
            reference: false,
            appearance: OccurrenceAppearance::default(),
            properties: BTreeMap::new(),
        }
    }

    /// 是否应进入视口可见集。
    pub fn is_visible(&self) -> bool {
        self.suppression == OccurrenceSuppression::Active
            && self.visibility == OccurrenceVisibility::Visible
    }

    /// 是否作为活动刚体参与装配求解。
    pub fn participates_in_solve(&self) -> bool {
        self.suppression == OccurrenceSuppression::Active && !self.fixed && !self.reference
    }

    pub(super) fn apply(&mut self, value: &OccurrenceOverride) {
        if let Some(name) = &value.name {
            self.name = Some(name.clone());
        }
        if let Some(transform) = &value.local_transform {
            self.local_transform = *transform;
        }
        if let Some(suppression) = value.suppression {
            self.suppression = suppression;
        }
        if let Some(visibility) = value.visibility {
            self.visibility = visibility;
        }
        if let Some(fixed) = value.fixed {
            self.fixed = fixed;
        }
        if let Some(reference) = value.reference {
            self.reference = reference;
        }
        if let Some(appearance) = &value.appearance {
            self.appearance = appearance.clone();
        }
        for (key, property) in &value.properties {
            match property {
                Some(property) => {
                    self.properties.insert(key.clone(), property.clone());
                }
                None => {
                    self.properties.remove(key);
                }
            }
        }
    }
}

/// occurrence 状态编辑错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OccurrenceStateError {
    /// occurrence 不存在于权威 DAG。
    UnknownOccurrence(ComponentId),
    /// 配置已存在。
    DuplicateConfiguration(ConfigurationId),
    /// 配置不存在。
    MissingConfiguration(ConfigurationId),
    /// 配置仍被子配置继承。
    ConfigurationHasChildren(ConfigurationId),
    /// 活动配置不能直接删除。
    ActiveConfiguration(ConfigurationId),
    /// 配置父引用不存在。
    MissingParentConfiguration(ConfigurationId),
    /// 配置继承形成环。
    ConfigurationCycle(ConfigurationId),
    /// 旧零件实例与 occurrence 目标定义不一致。
    TargetMismatch(ComponentId),
    /// 稳定实例路径不符合 occurrence DAG。
    InvalidPath(OccurrencePath),
}

/// occurrence 状态仓库规模统计。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OccurrenceStateStatistics {
    /// 配置数量。
    pub configuration_count: usize,
    /// 基础覆写数量。
    pub base_override_count: usize,
    /// 所有配置覆写数量。
    pub configuration_override_count: usize,
    /// 会话覆写数量。
    pub session_override_count: usize,
}
