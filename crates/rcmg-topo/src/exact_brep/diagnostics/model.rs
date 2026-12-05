//! 格式无关的拓扑健康摘要数据，不依赖CAD或产品DTO。
use alloc::vec::Vec;

/// 精确曲线表示的稳定分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactCurveKind {
    /// NURBS 曲线。
    Nurbs,
    /// 直线。
    Line,
    /// 旧式 XY 平面圆弧。
    Arc,
    /// 任意平面有向圆弧。
    CircularArc,
    /// 扫掠轨迹。
    SweepRail,
    /// 放样轨迹。
    LoftRail,
}

/// 精确曲面的稳定分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceKind {
    /// 偏置曲面。
    Offset,
    /// NURBS 曲面。
    Nurbs,
    /// 有理三角 Bé塞尔曲面。
    RationalTriangularBezier,
    /// 平面曲面或平面中性几何。
    Plane,
    /// 圆柱曲面。
    Cylinder,
    /// 球面。
    Sphere,
    /// 圆锥曲面。
    Cone,
    /// 圆环曲面。
    Torus,
    /// 旋转曲面。
    Revolution,
    /// 放样曲面。
    Loft,
    /// 拉伸曲面。
    Extrusion,
    /// 直纹曲面。
    Ruled,
    /// 曲线驱动的拉伸曲面。
    CurveExtrusion,
    /// 曲线驱动的旋转曲面。
    CurveRevolution,
    /// 曲线驱动的扫掠曲面。
    CurveSweep,
    /// 曲线驱动的放样曲面。
    CurveLoft,
}

/// 某类权威曲面的数量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactSurfaceCount {
    /// 返回元素、定义或内核的语义类别。
    pub kind: ExactSurfaceKind,
    /// 该类别的元素数量。
    pub count: usize,
}

/// 不修改输入的基础健康摘要；完整拓扑、材料及几何证明仍须由原验证Owner执行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactBRepDiagnostics {
    /// 拓扑引用与结构是否合法。
    pub topology_valid: bool,
    /// 基础结构/关联满足实体候选条件；不替代完整拓扑验证及实体几何审计。
    pub solid_ready: bool,
    /// 所有有向边是否具备参数曲线。
    pub parameterization_complete: bool,
    /// 顶点数量。
    pub vertex_count: usize,
    /// 边数量。
    pub edge_count: usize,
    /// 环数量。
    pub loop_count: usize,
    /// 面数量。
    pub face_count: usize,
    /// 壳数量。
    pub shell_count: usize,
    /// 实体数量。
    pub solid_count: usize,
    /// 闭合壳数量。
    pub closed_shell_count: usize,
    /// 开放壳数量。
    pub open_shell_count: usize,
    /// 无效拓扑引用数量。
    pub invalid_reference_count: usize,
    /// 拓扑键与对象标识不一致的数量。
    pub id_mismatch_count: usize,
    /// 不连续或未闭合的环数量。
    pub broken_loop_count: usize,
    /// 缺失参数曲线的有向边数量。
    pub missing_pcurve_count: usize,
    /// 仅被一个非退化面边出现位置使用的边索引。
    pub boundary_edges: Vec<usize>,
    /// 被两个以上非退化面边出现位置使用的边索引。
    pub non_manifold_edges: Vec<usize>,
    /// 未被任何面边界出现位置引用的边索引。
    pub unreferenced_edges: Vec<usize>,
    /// 未声明的疑似几何退化或非法参数边；参数范围不与世界长度容差比较。
    pub degenerate_edges: Vec<usize>,
    /// 原Owner显式标记的退化元数据；保留身份，不自动视为修复缺陷。
    /// 元数据若同时非法仍列入对应缺陷，不能靠标记吞掉坏输入。
    pub declared_degenerate_edges: Vec<usize>,
    /// 未被任何壳引用的面索引。
    pub unreferenced_faces: Vec<usize>,
    /// 按曲面类别统计的数量。
    pub surface_counts: Vec<ExactSurfaceCount>,
}

/// 诊断输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactBRepDiagnosticsError {
    /// 容差不是有限正数。
    InvalidTolerance,
}
