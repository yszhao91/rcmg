//! 标准件的稳定数据契约。

use serde::Serialize;

/// 标准件类别用于目录过滤和 BOM 分组。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StandardPartCategory {
    /// 滚动轴承和滑动轴承。
    Bearing,
    /// 螺钉、螺栓和螺母。
    Fastener,
    /// 平垫圈和弹性垫圈。
    Washer,
    /// 用于轴毂扭矩传递的平键。
    ParallelKey,
    /// 带螺纹或压入界面的封堵件。
    Plug,
}

impl StandardPartCategory {
    /// 返回 CLI 和持久化协议使用的稳定类别名称。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bearing => "bearing",
            Self::Fastener => "fastener",
            Self::Washer => "washer",
            Self::ParallelKey => "parallel_key",
            Self::Plug => "plug",
        }
    }
}

/// 尺寸来源，避免把企业目录项误称为国际标准。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CatalogSource {
    /// ISO 等国际标准。
    InternationalStandard,
    /// DIN、GB 等国家或区域标准。
    NationalStandard,
    /// 企业或制造商目录规范。
    Manufacturer,
}

/// 用于轻量显示、包络干涉和标准件替换的名义外形。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StandardPartEnvelope {
    /// 同轴环体包络。
    Ring {
        /// 名义内径。
        bore_diameter: f64,
        /// 名义外径。
        outer_diameter: f64,
        /// 轴向宽度。
        width: f64,
    },
    /// 可带通孔的圆柱包络。
    Cylinder {
        /// 名义外径。
        outer_diameter: f64,
        /// 轴向长度。
        length: f64,
        /// 可选名义通孔直径。
        bore_diameter: Option<f64>,
    },
    /// 内六角圆柱头螺钉包络。
    SocketHeadScrew {
        /// 螺纹公称直径。
        thread_nominal_diameter: f64,
        /// 头下公称长度。
        length: f64,
        /// 头部外径。
        head_diameter: f64,
        /// 头部高度。
        head_height: f64,
    },
    /// 长方体包络。
    RectangularPrism {
        /// 长度。
        length: f64,
        /// 宽度。
        width: f64,
        /// 高度。
        height: f64,
    },
}

/// 装配求解器可以消费的标准件连接界面。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InterfaceKind {
    /// 用于同轴配合和运动副的中心轴。
    Axis,
    /// 内圆柱或外圆柱配合面。
    Cylinder {
        /// 名义直径。
        diameter: f64,
        /// 有效配合长度。
        length: f64,
        /// `true` 表示内圆柱面。
        internal: bool,
    },
    /// 垂直于零件轴线的基准平面。
    Plane {
        /// 相对零件轴向原点的偏移。
        axial_offset: f64,
    },
    /// 可用于螺旋副或紧固连接的螺纹界面。
    Thread {
        /// 螺纹公称直径。
        nominal_diameter: f64,
        /// 螺距。
        pitch: f64,
        /// 有效螺纹长度。
        thread_length: f64,
        /// `true` 表示内螺纹。
        internal: bool,
        /// `true` 表示右旋螺纹。
        right_hand: bool,
    },
    /// 平键与轴槽、毂槽的接触包络。
    KeyContact {
        /// 接触长度。
        length: f64,
        /// 键宽。
        width: f64,
        /// 键高。
        height: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
/// 具名连接接口，把标准件名义尺寸映射到装配意图。
pub struct ConnectionInterface {
    /// 零件内部稳定接口 ID。
    pub id: &'static str,
    /// 装配意图角色。
    pub role: &'static str,
    /// 可供求解器解析的名义几何。
    pub geometry: InterfaceKind,
}

/// 一个稳定目录项；产品文档仅保存 `catalog_id` 和实例参数。
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct StandardPartDefinition {
    /// 跨文档稳定目录 ID。
    pub catalog_id: &'static str,
    /// BOM 分类。
    pub category: StandardPartCategory,
    /// 数据来源类型。
    pub source: CatalogSource,
    /// 标准号或企业规范号。
    pub standard: &'static str,
    /// 标准内型号。
    pub designation: &'static str,
    /// 面向用户的名称。
    pub name: &'static str,
    /// 轻量显示和空间分析使用的名义包络。
    pub envelope: StandardPartEnvelope,
    /// 装配、替换和自动配合可消费的接口列表。
    pub interfaces: &'static [ConnectionInterface],
}
