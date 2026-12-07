use alloc::{borrow::Cow, vec::Vec};
use core::fmt;
use rcmg_core::{FloatScalar, XYZ};

/// 折线输入点数与单次输出样本数预算；不限制几何尺寸或世界范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolylinePathLimits {
    /// 构建时允许的最大输入点数。
    pub max_points: usize,
    /// 一次裁剪或重采样允许的最大输出样本数。
    pub max_output_samples: usize,
}

impl Default for PolylinePathLimits {
    fn default() -> Self {
        Self {
            max_points: 1_048_576,
            max_output_samples: 1_048_576,
        }
    }
}

/// 已验证的泛型三维折线路径，默认使用f64；可拥有或借用不可变点列。
///
/// 原点序与段索引保持不变；不自动焊接、删点或闭合。需要闭合时显式重复首点。
/// 构建 O(n)，自有点列常驻4n个标量、借用点列仅额外持有n个累计距离。
/// 距离查询 O(log n)，裁剪 O(log n+k)。
/// 不提供原位修改；作者变更后重新构建，避免累计长度与点列失配。
#[derive(Debug, Clone, PartialEq)]
pub struct PolylinePath<'a, T: FloatScalar = f64> {
    pub(super) points_m: Cow<'a, [XYZ<T>]>,
    pub(super) stations_m: Vec<T>,
    pub(super) limits: PolylinePathLimits,
}

/// 查询距离恰好位于内部源顶点时选择哪侧切向，不改变该顶点的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolylineVertexSide {
    /// 选择到达顶点的段；CAD既有路径阵列采用此约定。
    Incoming,
    /// 选择离开顶点的段；路径铺设默认采用此约定。
    Outgoing,
}

/// 路径采样结果及原始段内定位，可供实例铺设、路径动画或建模使用。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolylineSample<T: FloatScalar = f64> {
    /// 世界/作者坐标（m），坐标系与输入相同。
    pub position_m: XYZ<T>,
    /// 原始段的前进单位切线，无量纲；内部顶点按查询侧策略选择，终点采用入段。
    pub tangent: XYZ<T>,
    /// 从路径起点累计的距离（m）。
    pub distance_m: T,
    /// 原始点列中的段起点索引。
    pub segment_index: usize,
    /// 段内归一化参数，位于 `[0,1]`。
    pub segment_parameter: T,
}

/// 路径合同、数值表示或调用预算错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolylinePathError {
    /// 至少需要两个点。
    InsufficientPoints,
    /// 输入超出点数预算。
    PointLimitExceeded { requested: usize, maximum: usize },
    /// 最小允许段长必须为有限非负的米制值。
    InvalidMinimumSegmentLength,
    /// 指定点含 NaN 或无穷。
    NonFinitePoint { index: usize },
    /// 指定段长度不大于调用者指定下限（零长度始终拒绝）。
    DegenerateSegment { index: usize },
    /// 差分、长度或严格递增累计距离超出所选标量可表示范围。
    UnrepresentableLength { index: usize },
    /// 指定输出样本的距离无法与前一样本区分；不是源路径段错误。
    UnrepresentableSampling { sample_index: usize },
    /// 查询距离不是 `[0,total_length]` 内的有限值；不默默夹取。
    InvalidDistance,
    /// 区间倒置，或采样段数/最大间距无效。
    InvalidSamplingRange,
    /// 单次请求输出超过预算。
    OutputLimitExceeded { requested: usize, maximum: usize },
    /// 分配失败，原路径不发生变化。
    AllocationFailed,
}

impl fmt::Display for PolylinePathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsufficientPoints => f.write_str("折线路径至少需要两个点"),
            Self::PointLimitExceeded { requested, maximum } => {
                write!(f, "路径点数{requested}超过预算{maximum}")
            }
            Self::InvalidMinimumSegmentLength => f.write_str("最小段长必须是有限非负m值"),
            Self::NonFinitePoint { index } => write!(f, "路径点{index}不是有限坐标"),
            Self::DegenerateSegment { index } => write!(f, "路径段{index}长度退化或不满足最小段长"),
            Self::UnrepresentableLength { index } => {
                write!(f, "路径段{index}的长度或累计距离超出所选标量可表示范围")
            }
            Self::UnrepresentableSampling { sample_index } => {
                write!(f, "路径采样点{sample_index}的距离无法用所选标量区分")
            }
            Self::InvalidDistance => f.write_str("采样距离必须位于路径的有限闭区间内"),
            Self::InvalidSamplingRange => f.write_str("路径采样区间、段数或最大间距无效"),
            Self::OutputLimitExceeded { requested, maximum } => {
                write!(f, "路径输出样本{requested}超过预算{maximum}")
            }
            Self::AllocationFailed => f.write_str("路径数据分配失败"),
        }
    }
}

impl core::error::Error for PolylinePathError {}
