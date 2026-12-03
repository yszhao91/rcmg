use alloc::{collections::BTreeMap, vec::Vec};
use core::fmt;

use rcmg_core::XYZ;
use rcmg_spatial::{AdaptiveBoundsError, AdaptivePointError};

/// 干涉检查结果。
#[derive(Debug, Clone)]
pub struct InterferenceResult {
    pub has_interference: bool,
    pub interfering_pairs: Vec<(usize, usize)>,
    /// 当前三角形表面窄相尚不提供实体布尔体积，未计算时为零。
    pub interference_volume: f32,
    /// 当前三角形表面窄相只证明表面相交，未计算实体穿透时为零。
    pub max_penetration: f32,
}

impl InterferenceResult {
    pub(super) fn separated() -> Self {
        Self {
            has_interference: false,
            interfering_pairs: Vec::new(),
            interference_volume: 0.0,
            max_penetration: 0.0,
        }
    }
}

/// 间隙分析结果。
#[derive(Debug, Clone)]
pub struct ClearanceResult {
    pub min_clearance: f32,
    pub closest_points: Option<(XYZ, XYZ)>,
    pub clearance_histogram: BTreeMap<u32, usize>,
}

/// 网格空间分析的显式错误。
#[derive(Debug)]
pub enum SpatialAnalysisError {
    InvalidTolerance,
    InvalidSampleDensity,
    InvalidSearchDistance,
    InvalidIndexCount {
        mesh: u8,
        index_count: usize,
    },
    NonFiniteVertex {
        mesh: u8,
        vertex: usize,
    },
    VertexIndexOutOfBounds {
        mesh: u8,
        triangle: usize,
        index: u32,
        vertex_count: usize,
    },
    EmptySurface {
        mesh: u8,
    },
    BoundsIndex(AdaptiveBoundsError),
    PointIndex(AdaptivePointError),
    InternalInvariant(&'static str),
}

impl fmt::Display for SpatialAnalysisError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => formatter.write_str("干涉容差必须是有限非负数"),
            Self::InvalidSampleDensity => formatter.write_str("每个三角形的采样密度必须大于零"),
            Self::InvalidSearchDistance => formatter.write_str("表面近邻搜索距离必须是有限非负数"),
            Self::InvalidIndexCount { mesh, index_count } => {
                write!(
                    formatter,
                    "网格 {mesh} 的索引数量 {index_count} 不是三的倍数"
                )
            }
            Self::NonFiniteVertex { mesh, vertex } => {
                write!(formatter, "网格 {mesh} 的顶点 {vertex} 包含非有限坐标")
            }
            Self::VertexIndexOutOfBounds {
                mesh,
                triangle,
                index,
                vertex_count,
            } => write!(
                formatter,
                "网格 {mesh} 的三角形 {triangle} 引用顶点 {index}，但顶点数量只有 {vertex_count}",
            ),
            Self::EmptySurface { mesh } => write!(formatter, "网格 {mesh} 没有可分析的三角形表面"),
            Self::BoundsIndex(error) => write!(formatter, "包围体索引失败: {error}"),
            Self::PointIndex(error) => write!(formatter, "点索引失败: {error}"),
            Self::InternalInvariant(reason) => {
                write!(formatter, "网格空间分析内部约束失败: {reason}")
            }
        }
    }
}

impl From<AdaptiveBoundsError> for SpatialAnalysisError {
    fn from(value: AdaptiveBoundsError) -> Self {
        Self::BoundsIndex(value)
    }
}

impl From<AdaptivePointError> for SpatialAnalysisError {
    fn from(value: AdaptivePointError) -> Self {
        Self::PointIndex(value)
    }
}
