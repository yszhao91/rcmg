//! 原区间证书的公开数学入口；Topo只消费结果。
use super::{ParametricCurve, identity, planar_interval};

impl ParametricCurve {
    /// 认证相同几何对应的两个完整参数区间；Some(true)是证明，None是未知。
    ///
    /// 目前认证原表示相同及精确反向Line参数对应，不把近似投影作为同一性。
    /// range使用各自原生参数，tolerance为m，必须有限非负。
    pub fn coincident_interval(
        &self,
        other: &Self,
        range: (f32, f32),
        other_range: (f32, f32),
        tolerance: f32,
    ) -> Option<bool> {
        identity::coincident_interval(self, other, range, other_range, tolerance)
    }

    /// 在XY投影上认证完整参数区间是否在tolerance m内退化；未知保留None。
    ///
    /// 线段用原精确谓词，Bezier/NURBS用原向外界；不能以少量样点判常量。
    pub fn planar_interval_is_degenerate(&self, range: (f32, f32), tolerance: f32) -> Option<bool> {
        planar_interval::is_degenerate(self, range, tolerance)
    }
}
