//! 拟合结果与显式失败合同。
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_linalg::GenericLinearSolveError;

/// 拟合曲线及其在弦长采样参数处的真实残差；长度单位与输入点相同。
#[derive(Debug, Clone)]
pub struct FitResult<T: FloatScalar> {
    /// 控制点；曲线次数严格保持调用方请求，不静默降阶。
    pub control_points: Vec<XYZ<T>>,
    /// B样条节点；Bezier结果为None，其节点为两端各degree+1次的0和1。
    pub knots: Option<Vec<T>>,
    /// 有理权重；本模块当前只生成多项式曲线，因此为None（等权）。
    pub weights: Option<Vec<T>>,
    /// 输入点到对应参数曲线点的距离均方根（RMS），不是最大误差。
    pub error: T,
    /// 输入点到对应参数曲线点的最大距离；不是整条连续曲线的Hausdorff界。
    pub max_error: T,
}

/// 曲线拟合失败；求解器失败与目标未达到均不能当作零误差成功。
#[derive(Debug, Clone, PartialEq)]
pub enum FitError<T: FloatScalar> {
    /// 至少需要两个有序采样点。
    InsufficientPoints,
    /// 要求1 <= degree < points.len()，不自动降阶。
    InvalidDegree,
    /// 要求degree < control_count <= points.len()。
    InvalidControlCount,
    /// 输入点含NaN或无穷值。
    NonFiniteInput,
    /// 最大样本残差容差必须为正有限数。
    InvalidTolerance,
    /// 连续点重合，或弦长参数在当前标量精度下不再严格递增。
    DegenerateParameterization,
    /// 矩阵或节点长度不能在当前平台的地址空间中表示。
    SizeOverflow,
    /// 原公共线性求解器的错误，不替换成零向量。
    LinearSolve(GenericLinearSolveError),
    /// 有限输入的中间差值、控制点或残差超出当前标量范围。
    NumericalRange,
    /// 已求得曲线，但真实最大样本残差未达到要求。
    ToleranceNotMet {
        /// 请求的最大距离，或插值的舍入误差上限。
        tolerance: T,
        /// 实际距离均方根。
        rms_error: T,
        /// 实际最大距离。
        max_error: T,
    },
}

impl<T: FloatScalar> core::fmt::Display for FitError<T> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InsufficientPoints => formatter.write_str("拟合至少需要两个有序点"),
            Self::InvalidDegree => formatter.write_str("拟合次数须为正且小于采样点数"),
            Self::InvalidControlCount => formatter.write_str("控制点数须大于次数且不超过采样点数"),
            Self::NonFiniteInput => formatter.write_str("拟合输入包含非有限点"),
            Self::InvalidTolerance => formatter.write_str("拟合容差须为正有限数"),
            Self::DegenerateParameterization => formatter.write_str("弦长参数不能严格递增"),
            Self::SizeOverflow => formatter.write_str("拟合稠密存储尺寸溢出"),
            Self::LinearSolve(error) => write!(formatter, "拟合线性求解失败：{error}"),
            Self::NumericalRange => formatter.write_str("拟合计算超出标量可表示范围"),
            Self::ToleranceNotMet {
                tolerance,
                rms_error,
                max_error,
            } => write!(
                formatter,
                "拟合残差未达标：容差={tolerance:?}，RMS={rms_error:?}，最大值={max_error:?}"
            ),
        }
    }
}

impl<T: FloatScalar> core::error::Error for FitError<T> {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::LinearSolve(error) => Some(error),
            _ => None,
        }
    }
}
