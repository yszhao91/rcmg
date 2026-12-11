//! 曲线偏移的原点列、策略、资源与错误合同。
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 原作者参数对应的偏移采样；坐标与距离同单位，Xor中为m。
/// 保留自交和闭合端口，不提供未经认证的自交标记。
#[derive(Debug, Clone)]
pub struct OffsetCurve<T: FloatScalar = f64> {
    /// 偏移点，按原参数方向排列。
    pub points: Vec<XYZ<T>>,
    /// 与点逐项对应的原生参数，不是归一化长度。
    pub parameters: Vec<T>,
    /// 采样状态总数；每状态调用一次evaluate和距离函数；非零距离才求tangent。
    pub evaluations: usize,
    /// Adaptive通过面板的四分点最大弦差；Uniform为None。
    /// 仅样点估计，不证明任意曲线在未采样位置的最大误差。
    pub max_sampled_deviation: Option<T>,
}

/// 偏移方向公式；向量无量纲、非零有限，可不预先归一化。
#[derive(Debug, Clone, Copy)]
pub enum OffsetDirection<T> {
    /// 沿normal×tangent，不据此认证整条曲线共面。
    CrossTangent(XYZ<T>),
    /// 将reference投影到切向正交平面；不是Frenet标架。
    ProjectedReference(XYZ<T>),
}

/// 采样策略；两种策略复用同一偏移状态求值。
#[derive(Debug, Clone, Copy)]
pub enum OffsetSampling<T> {
    /// 固定点数（至少2），原生域均匀分布；不承诺误差界。
    Uniform { points: usize },
    /// 以每面板1/4、1/2、3/4样点到弦的距离估计细分需求。
    /// 样点通过阈值为请求tolerance的一半，为样点间峰值留裕量，仍非连续证书。
    /// tolerance与坐标同单位；种子段至少1；深度最多64。
    Adaptive {
        chord_tolerance: T,
        initial_segments: usize,
        max_depth: u8,
    },
}

/// 整个操作的累计资源预算，不重置到每个面板。
#[derive(Debug, Clone, Copy)]
pub struct OffsetOptions<T> {
    /// 采样策略。
    pub sampling: OffsetSampling<T>,
    /// 全部输出点上限，不是分配器总字节上限。
    pub max_output_points: usize,
    /// 全部采样状态上限；回调内部成本不由此界定。
    pub max_evaluations: usize,
}

/// 原子失败，不返回可被当作成功的半成品。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetError {
    /// 当前表示或空间方向不能保留所请求的解析XY偏移类型。
    UnsupportedRepresentation,
    /// 采样选项非法。
    InvalidOptions,
    /// 原生域非法、非有限或零长。
    InvalidDomain,
    /// 方向非法或与切向平行，不能定义所选法向。
    InvalidDirection,
    /// 曲线求值、切向或距离非有限/不正则。
    InvalidSample,
    /// 运算或结果超出原标量数值域。
    NumericRange,
    /// 原参数不能继续细分。
    NumericResolution,
    /// 输出点预算耗尽。
    PointBudget,
    /// 累计求值预算耗尽。
    EvaluationBudget,
    /// 深度耗尽且仍超差。
    DepthLimit,
    /// 调用方取消。
    Cancelled,
    /// 缓冲分配失败。
    Allocation,
}
impl core::fmt::Display for OffsetError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::UnsupportedRepresentation => "当前表示不能保留所请求的解析XY偏移类型",
            Self::InvalidOptions => "偏移采样选项非法",
            Self::InvalidDomain => "偏移曲线原生参数域非法",
            Self::InvalidDirection => "偏移方向未定义",
            Self::InvalidSample => "偏移采样状态非法或不正则",
            Self::NumericRange => "偏移计算超出原标量数值域",
            Self::NumericResolution => "偏移参数不能继续细分",
            Self::PointBudget => "偏移输出点预算耗尽",
            Self::EvaluationBudget => "偏移求值预算耗尽",
            Self::DepthLimit => "偏移采样深度耗尽且仍超差",
            Self::Cancelled => "偏移操作已取消",
            Self::Allocation => "偏移缓冲分配失败",
        })
    }
}
impl core::error::Error for OffsetError {}
