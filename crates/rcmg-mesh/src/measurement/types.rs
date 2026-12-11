//! 测度结果、容量、数值与取消合同。
use rcmg_core::{Mat3, XYZ};

/// 借用快照的容量边界，不承诺字节数或墙钟时限。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshMeasureOptions {
    /// 输入顶点总数上限，包括未引用顶点。
    pub maximum_vertices: usize,
    /// 输入三角形数量上限。
    pub maximum_triangles: usize,
    /// 顶点校验、三角校验、三角积分的累计工作上限。
    pub maximum_work: usize,
    /// 有效体积绝对下限，单位 L³；0 仅拒绝零体积/不可表示结果。
    pub volume_tolerance: f64,
}
impl Default for MeshMeasureOptions {
    fn default() -> Self {
        Self {
            maximum_vertices: 1_000_000,
            maximum_triangles: 2_000_000,
            maximum_work: 5_000_000,
            volume_tolerance: 0.0,
        }
    }
}
/// 面片按输入重数累加的表面属性；不计算几何并集。
#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceProperties {
    /// 面积，单位 L²。
    pub area: f64,
    /// 面积加权质心，单位 L；不是顶点平均或体积质心。
    pub centroid: XYZ<f64>,
    /// 读取的三角形数，含零面积项。
    pub triangle_count: usize,
}
/// 已认证有向边界的单位密度属性；本结果不是闭合/嵌入证书。
#[derive(Clone, Debug, PartialEq)]
pub struct BoundaryMassProperties {
    /// 原边界绕序的有向体积，单位 L³。
    pub boundary_signed_volume: f64,
    /// 有向体积绝对值，单位 L³；物理解释以模块前置条件为准。
    pub volume: f64,
    /// 面积，单位 L²。
    pub surface_area: f64,
    /// 体积质心，单位 L。
    pub centroid: XYZ<f64>,
    /// 关于模型原点的单位密度惯性，Core 列主序，单位 L⁵。
    pub inertia_about_origin: Mat3<f64>,
    /// 关于体积质心的单位密度惯性，Core 列主序，单位 L⁵。
    pub inertia_about_centroid: Mat3<f64>,
    /// 实际参与积分的三角形数。
    pub triangle_count: usize,
}
/// 测度拒绝，不返回 NaN、原点或部分成功数值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshMeasureError {
    /// 参数无效。
    InvalidOptions,
    /// 没有三角形或没有顶点。
    Empty,
    /// 输入点非有限，携原顶点下标。
    NonFiniteVertex(usize),
    /// 三角引用越界，携原三角下标。
    InvalidTriangle(usize),
    /// 输入容量超过上限。
    InputBudget,
    /// 校验和积分累计工作超限。
    WorkBudget,
    /// 全部面片面积为零。
    DegenerateSurface,
    /// 体积为零或未超过调用方阈值。
    DegenerateVolume,
    /// 运算或结果不可表示，不是经过认证的零值。
    NumericalRange,
}
impl core::fmt::Display for MeshMeasureError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "三角边界测度被拒绝: {self:?}")
    }
}
impl core::error::Error for MeshMeasureError {}
/// 工作回调原始错误与内核错误分别保留。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeshMeasureWorkError<E> {
    /// 内核拒绝。
    Measure(MeshMeasureError),
    /// 回调错误/取消，不返回部分属性。
    Work(E),
}
impl<E: core::fmt::Display> core::fmt::Display for MeshMeasureWorkError<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Measure(e) => e.fmt(f),
            Self::Work(e) => write!(f, "测度工作中断: {e}"),
        }
    }
}
impl<E: core::error::Error + 'static> core::error::Error for MeshMeasureWorkError<E> {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(match self {
            Self::Measure(e) => e,
            Self::Work(e) => e,
        })
    }
}
