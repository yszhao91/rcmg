//! B-Rep 质量属性的精度策略、结果及显式错误。

use core::fmt;
use rcmg_topo::TessellationError;

/// B-Rep 质量属性积分参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactMassPropertiesOptions {
    /// 曲面离散的最大弦高误差。
    pub chord_tolerance: f32,
    /// 单条曲线的最大递归细分深度。
    pub max_curve_depth: usize,
    /// 判定退化体积的绝对阈值。
    pub volume_tolerance: f64,
}

impl Default for ExactMassPropertiesOptions {
    fn default() -> Self {
        Self {
            chord_tolerance: 1.0e-4,
            max_curve_depth: 16,
            volume_tolerance: 1.0e-12,
        }
    }
}

impl ExactMassPropertiesOptions {
    /// 为实体完整性验证生成尺度相关的快速积分预算。
    ///
    /// 完整性验证只需要证明边界形成有限正体积；面向用户的质量属性查询仍应
    /// 使用 [`Self::default`] 或显式精度。该档位保持误差上界，同时避免在每次
    /// 参数化特征提交时对大量圆孔边界进行高精度离散。
    pub fn for_integrity_extent(extent: f32) -> Self {
        let extent = if extent.is_finite() && extent > 1.0e-6 {
            extent
        } else {
            1.0
        };
        Self {
            chord_tolerance: (extent * 5.0e-4).clamp(1.0e-5, 5.0e-2),
            max_curve_depth: 10,
            volume_tolerance: Self::default().volume_tolerance,
        }
    }
}

/// 单位密度下的闭合实体质量属性。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactMassProperties {
    /// 输入边界原始绕序产生的有向体积；有效外壳为正，整体反向外壳为负。
    pub boundary_signed_volume: f64,
    /// 模型长度单位三次方表示的体积。
    pub volume: f64,
    /// 模型坐标中的体积质心。
    pub centroid: [f64; 3],
    /// 关于模型原点的单位密度惯性张量，行优先排列。
    pub inertia_about_origin: [f64; 9],
    /// 关于实体质心的单位密度惯性张量，行优先排列。
    pub inertia_about_centroid: [f64; 9],
    /// 实际参与积分的边界三角形数量。
    pub triangle_count: usize,
}

/// B-Rep 质量属性计算失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactMassPropertiesError {
    /// 数值参数不合法。
    InvalidOptions(&'static str),
    /// 拓扑没有闭合实体，或混入了不属于实体的面。
    NotClosedSolid,
    /// 精确曲面无法按当前 Provider 网格化。
    Tessellation(TessellationError),
    /// 边界积分没有形成有效正体积。
    DegenerateVolume,
}

impl fmt::Display for ExactMassPropertiesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOptions(message) => write!(formatter, "质量属性参数无效: {message}"),
            Self::NotClosedSolid => formatter.write_str("质量属性要求全部面属于闭合实体壳"),
            Self::Tessellation(error) => write!(formatter, "质量属性边界离散失败: {error:?}"),
            Self::DegenerateVolume => formatter.write_str("边界积分没有形成有效正体积"),
        }
    }
}
