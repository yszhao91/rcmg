//! B-Rep 子拓扑拾取的公共合同。

use core::fmt;

use rcmg_core::XYZ;
use rcmg_geometry::ConvexVolume;
use rcmg_spatial::AdaptiveBoundsError;

use crate::{EdgeId, FaceId, VertexId, tessellation::TessellationError};

/// 已由显示、分析或交换管线生成的拾取派生几何。
///
/// 三个数组的下标必须与对应 B-Rep 顶点、边、面 ID 一致。调用方可以把同一份
/// 误差受控派生结果同时用于显示和拾取，避免为交互重复网格化精确拓扑。
#[derive(Debug, Clone, Default)]
pub struct BRepPickGeometry {
    /// 按 `VertexId` 排列的精确顶点。
    pub vertices: alloc::vec::Vec<XYZ<f32>>,
    /// 按 `EdgeId` 排列的误差受控折线。
    pub edge_polylines: alloc::vec::Vec<alloc::vec::Vec<XYZ<f32>>>,
    /// 按 `FaceId` 排列的误差受控三角形。
    pub face_triangles: alloc::vec::Vec<alloc::vec::Vec<[XYZ<f32>; 3]>>,
}

/// B-Rep 拾取索引构建参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BRepPickOptions {
    /// 面和边派生网格的弦高误差。
    pub chord_tolerance: f32,
    /// 索引支持的最大顶点选择距离。
    pub maximum_vertex_tolerance: f32,
    /// 索引支持的最大边选择距离。
    pub maximum_edge_tolerance: f32,
}

impl Default for BRepPickOptions {
    fn default() -> Self {
        Self {
            chord_tolerance: 1.0e-3,
            maximum_vertex_tolerance: 2.0e-2,
            maximum_edge_tolerance: 1.5e-2,
        }
    }
}

/// 一次有限射线拾取查询。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BRepRayPickQuery {
    /// 射线起点。
    pub origin: XYZ<f32>,
    /// 射线方向，不要求预归一化。
    pub direction: XYZ<f32>,
    /// 射线最大长度。
    pub maximum_distance: f32,
    /// 当前视图缩放对应的顶点模型空间容差。
    pub vertex_tolerance: f32,
    /// 当前视图缩放对应的边模型空间容差。
    pub edge_tolerance: f32,
}

/// 命中的稳定 B-Rep 子拓扑。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BRepPickElement {
    /// 顶点。
    Vertex(VertexId),
    /// 边。
    Edge(EdgeId),
    /// 面。
    Face(FaceId),
}

/// 一个经过几何复核的拾取结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BRepPickHit {
    /// 稳定子拓扑 ID。
    pub element: BRepPickElement,
    /// 沿射线方向的命中深度。
    pub ray_distance: f32,
    /// 模型空间命中点。
    pub point: XYZ<f32>,
    /// 射线与目标几何的最短偏差，面命中恒为零。
    pub deviation: f32,
}

/// B-Rep 框选查询。
#[derive(Debug, Clone, PartialEq)]
pub struct BRepVolumePickQuery {
    /// 由屏幕矩形生成的有限凸选择体。
    pub volume: ConvexVolume,
    /// `true` 表示相交即选中，`false` 表示图元必须完全包含。
    pub crossing: bool,
}

/// 一个框选命中的稳定子拓扑及代表点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BRepVolumePickHit {
    /// 稳定子拓扑 ID。
    pub element: BRepPickElement,
    /// 用于选择锚点和后续命令的模型空间代表点。
    pub point: XYZ<f32>,
}

/// B-Rep 拾取索引错误。
#[derive(Debug, Clone, PartialEq)]
pub enum BRepPickError {
    /// 构建参数或查询参数非法。
    InvalidInput(&'static str),
    /// 精确拓扑无法生成拾取派生网格。
    Tessellation(TessellationError),
    /// 空间候选索引失败。
    Spatial(AdaptiveBoundsError),
}

impl fmt::Display for BRepPickError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(message) => formatter.write_str(message),
            Self::Tessellation(error) => write!(formatter, "B-Rep 拾取三角化失败: {error:?}"),
            Self::Spatial(error) => write!(formatter, "B-Rep 拾取空间索引失败: {error:?}"),
        }
    }
}
