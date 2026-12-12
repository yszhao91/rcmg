//! 平面排列的曲线策略合同，不另造公共求交报告。
use super::PlanarCurveProjection;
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
    /// 原生参数域的检查查询报告；交点t2必须Some，未解决区域不可视为无交。
    fn intersections(
        &self,
        other: &Self,
        tolerance: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError>;
    /// 原生自交报告；未实现的策略默认未知，不能用空候选证明无自交。
    fn self_intersections(
        &self,
        tolerance: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        let range = self.parameter_range();
        if !tolerance.is_finite()
            || tolerance <= 0.
            || !range.0.is_finite()
            || !range.1.is_finite()
            || range.0 >= range.1
        {
            return Err(rcmg_curve::CurveIntersectionError::InvalidInput);
        }
        Ok(rcmg_curve::CurveIntersectionReport {
            intersections: alloc::vec::Vec::new(),
            unresolved: alloc::vec![rcmg_curve::UnresolvedCurveRegion {
                ranges: [range; 2],
                reason: rcmg_curve::UnresolvedReason::SelfIntersectionCoverage
            }],
            visited_regions: 0,
        })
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
