//! 有限凸裁剪的规范结果；坐标仍复用Polygon2，不另建可变几何作者。
use alloc::vec::Vec;
use rcmg_geometry::{Polygon2, certified_predicates::HalfPlaneError};
use rcmg_scalar::Interval64;
/// 每条入边的原约束来源；索号仅属于本次调用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipConstraint {
    /// 初始框逆时针四边，0底/1右/2顶/3左。
    BoxEdge(u8),
    /// 调用方半平面切片索号。
    HalfPlane(usize),
}
/// 凸材料裁剪结果；零/一维接触没有面积，polygon为空。
#[derive(Clone, Debug, PartialEq)]
pub struct HalfPlaneClip {
    /// CCW净轮廓，原生f64，m；不是精确代数坐标。
    pub polygon: Polygon2<f64>,
    /// 同序真实顶点包围，m；与拓扑的精确判侧资格分开。
    pub vertex_bounds_m: Vec<[Interval64; 2]>,
    /// 第i项从前一点到第i点，对应同序原约束。
    pub incoming_constraints: Vec<ClipConstraint>,
    /// 已实际收费的约束验证/顶点访问，非耗时估计。
    pub work_units: usize,
}
/// 输入/中间记录和累计工作预算；不按时间中断单个几何构造。
#[derive(Clone, Copy, Debug)]
pub struct HalfPlaneClipOptions {
    /// 输入半平面上限，不含框四边。
    pub max_planes: usize,
    /// 任何一轮的顶点记录上限，含开始的四顶点。
    pub max_vertices: usize,
    /// 原约束校验与顶点分类/构造访问累计上限。
    pub max_work: usize,
}
impl Default for HalfPlaneClipOptions {
    fn default() -> Self {
        Self {
            max_planes: 100_000,
            max_vertices: 100_004,
            max_work: 10_000_000,
        }
    }
}
/// 无部分成功；作者输入始终只借用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HalfPlaneClipError {
    /// 非有限或倒置初始框。
    InvalidBounds,
    /// 原半平面构造/判号不能获资格。
    Geometry(HalfPlaneError),
    /// 数量、计数加法或累计工作超限。
    BudgetExceeded,
    /// 调用方停止，没有半份结果。
    Cancelled,
    /// 正面积材料的f64轮廓无法保留本次拓扑或交点应唯一却不唯一。
    NumericResolution,
}
impl From<HalfPlaneError> for HalfPlaneClipError {
    fn from(e: HalfPlaneError) -> Self {
        Self::Geometry(e)
    }
}
impl core::fmt::Display for HalfPlaneClipError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "HalfPlaneClip: {self:?}")
    }
}
#[cfg(feature = "std")]
impl std::error::Error for HalfPlaneClipError {}
