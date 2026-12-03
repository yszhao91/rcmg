//! 平面排列的输入能力和输出数据。

use alloc::vec::Vec;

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

/// 可进入通用平面排列的参数曲线能力。
pub trait PlanarArrangementCurve: Clone {
    /// 有效参数域。
    fn parameter_range(&self) -> (f32, f32);
    /// 参数处二维位置。
    fn point(&self, parameter: f32) -> [f32; 2];
    /// 参数处一阶导数。
    fn derivative(&self, parameter: f32) -> [f32; 2];
    /// 是否为周期闭合曲线。
    fn is_closed(&self) -> bool {
        false
    }
    /// 认证完整原生参数区间的二维轨迹是否在几何预算内退化。
    ///
    /// Some(true)才允许删除；Some(false)必须有超过预算的轨迹证据。
    /// None表示未认证，端点或有限样点重合均不能升级为完整退化证明。
    /// 实现必须核查有限正容差、原生参数域及区间；不得改变来源参数化。
    fn interval_is_degenerate(&self, _range: (f32, f32), _tolerance: f32) -> Option<bool> {
        None
    }
    /// 与另一条同类曲线的离散交点。
    fn intersections(&self, other: &Self, tolerance: f32) -> Vec<PlanarCurveIntersection>;
    /// 曲线自身的非相邻参数交点。
    fn self_intersections(&self, _tolerance: f32) -> Vec<PlanarCurveIntersection> {
        Vec::new()
    }
    /// 是否存在连续重合区间。
    fn overlaps(&self, _other: &Self, _tolerance: f32) -> bool {
        false
    }
    /// 认证当前两个完整参数片段是否具有相同几何轨迹，方向可相反。
    ///
    /// `Some(true)` 才允许合并；`Some(false)` 是显式的完整片段不等证书。
    /// `None` 表示未认证，不能由连续重合布尔值的 false 或有限采样相等替代。
    fn coincident_interval(
        &self,
        _other: &Self,
        _range: (f32, f32),
        _other_range: (f32, f32),
        _tolerance: f32,
    ) -> Option<bool> {
        None
    }
    /// 将二维点投影到指定原生参数区间。
    ///
    /// 返回 `None` 时 Arrangement 使用带误差阈值的自适应曲线离散回退。
    fn project_interval(
        &self,
        _point: [f32; 2],
        _parameter_start: f32,
        _parameter_end: f32,
        _tolerance: f32,
    ) -> Option<PlanarCurveProjection> {
        None
    }
}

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
