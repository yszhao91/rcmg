//! 四边边界约束曲面的 NURBS 控制网格求解。

extern crate alloc;

mod quality;
mod solve;

use core::fmt;

use crate::{
    NurbsSurface, SurfaceBoundaryTrace, SurfaceContinuityLevel, SurfaceContinuityOptions,
    SurfaceContinuityReport,
};

/// 一条边界及其目标连续性。
#[derive(Debug, Clone, PartialEq)]
pub struct BoundarySurfaceConstraint {
    /// 来源曲面边界微分轨迹。
    pub trace: SurfaceBoundaryTrace,
    /// 要求达到的 G0、G1 或 G2 等级。
    pub continuity: SurfaceContinuityLevel,
    /// 跨边界导数相对对边距离的比例。
    pub tangent_scale: f32,
}

/// 按参数域下、右、上、左顺序排列的四边定义。
#[derive(Debug, Clone, PartialEq)]
pub struct BoundarySurfaceDefinition {
    /// V=0，规范方向为 U 从 0 到 1。
    pub bottom: BoundarySurfaceConstraint,
    /// U=1，规范方向为 V 从 0 到 1。
    pub right: BoundarySurfaceConstraint,
    /// V=1，规范方向为 U 从 0 到 1。
    pub top: BoundarySurfaceConstraint,
    /// U=0，规范方向为 V 从 0 到 1。
    pub left: BoundarySurfaceConstraint,
}

/// 边界面控制网格选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundarySurfaceOptions {
    /// U、V 方向控制点数量；当前使用同阶方形控制网格。
    pub control_count: usize,
    /// 四条边在角点允许的最大位置偏差。
    pub corner_tolerance: f32,
    /// Bernstein 插值线性系统主元阈值。
    pub pivot_tolerance: f32,
    /// 构造后连续性验收容差。
    pub verification: SurfaceContinuityOptions,
    /// 实际等级低于请求等级时是否拒绝结果。
    pub require_requested_continuity: bool,
}

impl Default for BoundarySurfaceOptions {
    fn default() -> Self {
        Self {
            control_count: 6,
            corner_tolerance: 1.0e-5,
            pivot_tolerance: 1.0e-8,
            verification: SurfaceContinuityOptions::default(),
            require_requested_continuity: true,
        }
    }
}

/// 已构造的精确 NURBS 边界面及输入规范化信息。
#[derive(Debug, Clone)]
pub struct BoundarySurfaceBuild {
    /// 权重为 1 的张量积 Bezier-NURBS 曲面。
    pub surface: NurbsSurface,
    /// 下、右、上、左边是否相对输入发生反转。
    pub reversed_boundaries: [bool; 4],
    /// 输入角点的最大闭合误差。
    pub maximum_corner_error: f32,
    /// 高阶约束在四个奇异角点处是否按专业曲面惯例放松。
    pub corner_constraints_relaxed: bool,
    /// 下、右、上、左四边构造后的实际连续性报告。
    pub continuity_reports: [SurfaceContinuityReport; 4],
}

/// 边界面求解错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundarySurfaceError {
    /// 控制点数量或数值容差无效。
    InvalidOptions,
    /// 边界轨迹不足、退化或含非有限微分数据。
    InvalidBoundary,
    /// 四条边不能在容差内组成闭环。
    CornerMismatch,
    /// G2 要求至少六个控制点。
    InsufficientDegree,
    /// Bernstein 全局插值矩阵奇异。
    SingularInterpolation,
    /// 生成面的微分轨迹无法完成验收。
    Verification,
    /// 至少一条边的实际连续性低于请求等级。
    ContinuityNotAchieved,
}

impl fmt::Display for BoundarySurfaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOptions => "边界面控制网格选项无效",
            Self::InvalidBoundary => "边界面输入轨迹无效或退化",
            Self::CornerMismatch => "四条边界不能在容差内闭合",
            Self::InsufficientDegree => "G2 边界面至少需要六个控制点",
            Self::SingularInterpolation => "边界 Bernstein 插值系统奇异",
            Self::Verification => "边界面构造后连续性验收失败",
            Self::ContinuityNotAchieved => "边界面实际连续性低于请求等级",
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for BoundarySurfaceError {}

/// 构造满足四边 G0/G1/G2 目标的张量积 NURBS 曲面。
pub fn build_boundary_surface(
    definition: &BoundarySurfaceDefinition,
    options: BoundarySurfaceOptions,
) -> Result<BoundarySurfaceBuild, BoundarySurfaceError> {
    solve::build(definition, options)
}
