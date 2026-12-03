//! 原精确轮廓与挤出来源DTO；不持第二作者或另一几何实现。
use alloc::{string::String, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, FaceId, LoopId, ShellId, VertexId};
/// 一条有向精确轮廓边。
#[derive(Debug, Clone)]
pub struct ExactProfileEdge {
    /// 用于拓扑命名的稳定来源。
    pub source_name: String,
    /// 有向起点。
    pub start: XYZ<f32>,
    /// 有向终点。
    pub end: XYZ<f32>,
    /// 原始解析支撑曲线。
    pub curve: CurveGeometry,
    /// 在支撑曲线上的有向参数范围。
    pub parameter_range: (f32, f32),
}

/// 外环或孔环。
#[derive(Debug, Clone)]
pub struct ExactProfileLoop {
    /// 环的稳定来源名。
    pub source_name: String,
    /// 按拓扑方向排列的边。
    pub edges: Vec<ExactProfileEdge>,
}

/// 带任意数量孔洞的平面区域。
#[derive(Debug, Clone)]
pub struct ExactProfileRegion {
    /// 区域稳定来源名。
    pub source_name: String,
    /// 逆时针外环。
    pub outer: ExactProfileLoop,
    /// 顺时针孔环。
    pub holes: Vec<ExactProfileLoop>,
}

/// 单条来源边在拉伸结果中的稳定拓扑对应关系。
#[derive(Debug, Clone)]
pub struct ExtrudedEdgeProvenance {
    /// 原始轮廓边来源。
    pub source_name: String,
    /// 轮廓边起点在底截面上的顶点。
    pub base_start_vertex: VertexId,
    /// 轮廓边起点在顶截面上的顶点。
    pub top_start_vertex: VertexId,
    /// 底部边。
    pub base_edge: EdgeId,
    /// 顶部边。
    pub top_edge: EdgeId,
    /// 轮廓边起点沿拉伸方向生成的真实边；平滑周期侧面的非缝处没有该边。
    pub vertical_start_edge: Option<EdgeId>,
    /// 对应侧面的边界环。
    pub side_loop: LoopId,
    /// 对应侧面。
    pub side_face: FaceId,
}

/// 单条轮廓环在底截面和顶截面中的稳定拓扑对应关系。
#[derive(Debug, Clone)]
pub struct ExtrudedLoopProvenance {
    /// 原始轮廓环来源。
    pub source_name: String,
    /// 底截面环。
    pub base_loop: LoopId,
    /// 顶截面环。
    pub top_loop: LoopId,
}

/// 单区域的面、壳和实体来源映射。
#[derive(Debug, Clone)]
pub struct ExtrudedRegionProvenance {
    /// 原始区域来源。
    pub source_name: String,
    /// 底面。
    pub base_face: FaceId,
    /// 顶面。
    pub top_face: FaceId,
    /// 区域生成的封闭壳。
    pub shell: ShellId,
    /// 精确实体序号。
    pub solid_index: usize,
}

/// 精确拉伸结果及拓扑命名种子。
#[derive(Debug, Clone)]
pub struct ExactExtrudeResult {
    /// 权威精确 B-Rep。
    pub topology: BRepTopology,
    /// 轮廓边来源映射。
    pub edges: Vec<ExtrudedEdgeProvenance>,
    /// 轮廓环来源映射。
    pub loops: Vec<ExtrudedLoopProvenance>,
    /// 区域来源映射。
    pub regions: Vec<ExtrudedRegionProvenance>,
}
