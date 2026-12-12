//! 平面排列的输入能力和输出数据。

mod output;
pub use output::{
    PlanarArrangement, PlanarBounds2D, PlanarCycle, PlanarFace, PlanarHalfEdge, PlanarNode,
};

/// 两条参数曲线的离散交点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarCurveIntersection {
    /// 二维交点。
    pub point: [f32; 2],
    /// 第一条曲线参数。
    pub first_parameter: f32,
    /// 第二条曲线参数。
    pub second_parameter: f32,
    /// 是否为切触而非横截相交。
    pub tangent: bool,
}

/// 二维点到一段参数曲线区间的最近投影。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarCurveProjection {
    /// 最近点的原生曲线参数。
    pub parameter: f32,
    /// 曲线上的最近二维点。
    pub point: [f32; 2],
    /// 输入点到最近点的欧氏距离。
    pub distance: f32,
}

mod curve;
pub use curve::PlanarArrangementCurve;

/// 一条带领域稳定 ID 的排列输入曲线。
#[derive(Debug, Clone)]
pub struct PlanarCurveInput<I, C> {
    /// 由调用领域持有的稳定来源 ID。
    pub source_id: I,
    /// 曲线策略对象。
    pub curve: C,
}

/// 平面排列构建选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarArrangementOptions {
    /// 顶点焊接和交点去重容差。
    pub tolerance: f32,
    /// 小于该参数跨度的区间不生成拓扑边。
    pub minimum_parameter_span: f32,
    /// 小于该绝对面积的环视为退化环。
    pub minimum_cycle_area: f32,
}

impl Default for PlanarArrangementOptions {
    fn default() -> Self {
        Self {
            tolerance: 1.0e-5,
            minimum_parameter_span: 1.0e-7,
            minimum_cycle_area: 1.0e-10,
        }
    }
}
