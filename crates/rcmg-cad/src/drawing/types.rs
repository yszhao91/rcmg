//! 工程图投影的稳定输入输出类型。

use alloc::{format, string::String, vec::Vec};
use core::fmt::{Display, Formatter};

use rcmg_core::XYZ;
use rcmg_topo::{EdgeId, FaceId, TessellationError};

/// 正投影视图布置标准。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingStandard {
    /// 第一角投影。
    FirstAngle,
    /// 第三角投影。
    ThirdAngle,
}

/// 工程图线的遮挡分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingLineVisibility {
    /// 从当前视向可见。
    Visible,
    /// 被实体表面遮挡。
    Hidden,
}

/// 工程图线的几何语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingLineKind {
    /// 模型拓扑边的投影。
    Model,
    /// 精确剖切面与模型面的交线。
    SectionBoundary,
    /// 按剖面闭环生成的填充线。
    Hatch,
    /// 断面或局部剖视的二维边界。
    BreakBoundary,
}

impl DrawingLineKind {
    /// 返回稳定、适合命令协议的名称。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::SectionBoundary => "section_boundary",
            Self::Hatch => "hatch",
            Self::BreakBoundary => "break_boundary",
        }
    }
}

/// 工程图线的权威来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawingLineSource {
    /// 可回溯的模型拓扑边。
    TopologyEdge(EdgeId),
    /// 可回溯的剖切来源面。
    SectionFace(FaceId),
    /// 装配实例路径及该实例局部拓扑边。
    InstanceEdge {
        /// 装配实例的稳定键。
        instance_key: String,
        /// 实例定义内的拓扑边标识。
        edge_id: EdgeId,
    },
    /// 装配实例路径及该实例局部拓扑面。
    InstanceFace {
        /// 装配实例的稳定键。
        instance_key: String,
        /// 实例定义内的拓扑面标识。
        face_id: FaceId,
    },
    /// 没有直接拓扑实体的派生线。
    Generated,
}

impl DrawingLineSource {
    /// 返回命令协议使用的来源类型。
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::TopologyEdge(_) => "topology_edge",
            Self::SectionFace(_) => "section_face",
            Self::InstanceEdge { .. } => "instance_edge",
            Self::InstanceFace { .. } => "instance_face",
            Self::Generated => "generated",
        }
    }

    /// 返回可选的拓扑索引。
    pub const fn index(&self) -> Option<usize> {
        match self {
            Self::TopologyEdge(id) => Some(id.0),
            Self::SectionFace(id) => Some(id.0),
            Self::InstanceEdge { edge_id, .. } => Some(edge_id.0),
            Self::InstanceFace { face_id, .. } => Some(face_id.0),
            Self::Generated => None,
        }
    }

    /// 返回用于派生可视对象 ID 的稳定标记。
    /// 返回可选的稳定装配实例路径。
    pub fn instance_key(&self) -> Option<&str> {
        match self {
            Self::InstanceEdge { instance_key, .. }
            | Self::InstanceFace { instance_key, .. } => Some(instance_key),
            _ => None,
        }
    }

    /// 生成可用于排序、缓存和持久化关联的稳定文本键。
    pub fn stable_key(&self) -> String {
        match self {
            Self::InstanceEdge { instance_key, edge_id } => {
                format!("instance_edge:{instance_key}:{}", edge_id.0)
            }
            Self::InstanceFace { instance_key, face_id } => {
                format!("instance_face:{instance_key}:{}", face_id.0)
            }
            _ => match self.index() {
                Some(index) => format!("{}:{index}", self.kind_name()),
                None => self.kind_name().into(),
            },
        }
    }
}

/// 一条连续且可回溯到精确拓扑边的二维工程图线。
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingProjectedEdge {
    /// 权威几何来源。
    pub source: DrawingLineSource,
    /// 线的工程图语义。
    pub kind: DrawingLineKind,
    /// 当前连续线段的可见性。
    pub visibility: DrawingLineVisibility,
    /// 图纸坐标折线，已应用视图比例。
    pub points: Vec<[f32; 2]>,
}

/// 二维投影视图边界。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawingViewBounds {
    /// 最小图纸坐标。
    pub minimum: [f32; 2],
    /// 最大图纸坐标。
    pub maximum: [f32; 2],
}

/// 一个完成隐藏线分类的正投影视图。
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingProjectedView {
    /// 可见线和可选隐藏线。
    pub edges: Vec<DrawingProjectedEdge>,
    /// 所有输出线的二维包围框。
    pub bounds: Option<DrawingViewBounds>,
}

/// 正投影视图生成参数。
#[derive(Debug, Clone, Copy)]
pub struct DrawingProjectionOptions {
    /// 从观察者指向模型的单位化前向方向。
    pub view_direction: XYZ<f32>,
    /// 期望的图纸向上方向。
    pub up_direction: XYZ<f32>,
    /// 模型单位到图纸单位的比例。
    pub scale: f32,
    /// 三维曲线与曲面的弦高容差。
    pub chord_tolerance: f32,
    /// 深度比较容差。
    pub depth_tolerance: f32,
    /// 是否输出隐藏线。
    pub include_hidden: bool,
}

/// 在模型空间中定义投影派生几何应保留的剖切半空间。
#[derive(Debug, Clone, Copy)]
pub struct DrawingProjectionHalfSpace {
    /// 剖切平面上的一点。
    pub origin: XYZ<f32>,
    /// 指向正侧的平面法向。
    pub normal: XYZ<f32>,
    /// 为真保留正侧，否则保留负侧。
    pub keep_positive: bool,
}

impl Default for DrawingProjectionOptions {
    fn default() -> Self {
        Self {
            view_direction: XYZ::new(0.0, 0.0, -1.0),
            up_direction: XYZ::new(0.0, 1.0, 0.0),
            scale: 1.0,
            chord_tolerance: 1.0e-3,
            depth_tolerance: 1.0e-4,
            include_hidden: false,
        }
    }
}

/// 工程图投影失败。
#[derive(Debug, Clone)]
pub enum DrawingProjectionError {
    /// 视向、向上方向、比例或容差无效。
    InvalidOptions(&'static str),
    /// 精确模型无法生成投影所需的派生离散数据。
    Tessellation(TessellationError),
    /// B-Rep 拓扑引用无效。
    InvalidTopology(&'static str),
}

impl Display for DrawingProjectionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidOptions(message) => write!(formatter, "工程图投影参数无效: {message}"),
            Self::Tessellation(error) => write!(formatter, "工程图投影离散失败: {error:?}"),
            Self::InvalidTopology(message) => write!(formatter, "工程图投影拓扑无效: {message}"),
        }
    }
}
