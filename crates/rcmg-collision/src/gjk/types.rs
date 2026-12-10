//! GJK 的单位、预算、结果与错误合同。
use core::fmt;

/// 接近查询选项；不携带产品、帧或作者状态。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GjkOptions {
    /// 接近容差，单位 m，必须有限且非负；零不代表精确代数认证。
    pub tolerance_m: f64,
    /// 最多支撑点对查询次数；零合法，返回未决且不执行回调。
    pub maximum_iterations: u32,
}

impl Default for GjkOptions {
    fn default() -> Self {
        Self {
            tolerance_m: 1.0e-7,
            maximum_iterations: 64,
        }
    }
}

/// 查询状态；调用者必须显式处理未决。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GjkStatus {
    /// 找到超过接近容差的支撑分离轴。
    Separated,
    /// 工作单纯形的最近距离已在容差内；不区分触碰与穿透。
    WithinTolerance,
    /// 当前预算或数值条件不足以完成分类。
    Unresolved(GjkStopReason),
}

/// 保留未决的实际原因。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GjkStopReason {
    /// 达到明确迭代预算。
    IterationLimit,
    /// 重复支撑点或距离不再改善，不能冒充无交。
    Stalled,
    /// 谓词或工作数值域不支持本次单纯形。
    NumericRange,
}

/// 一次查询的结果与有限工作记录。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GjkReport {
    /// 三态接近分类。
    pub status: GjkStatus,
    /// 已执行的支撑点对查询次数。
    pub iterations: u32,
    /// 当前最大分离轴距离估计，单位 m；不作为严格区间下界。
    pub lower_distance_m: f64,
    /// 单纯形最近点距离估计，单位 m；零预算或首轴提前分离时为 None。
    pub upper_distance_m: Option<f64>,
}

/// 输入或支撑回调错误，不能转换为普通未命中。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GjkError {
    /// 容差为负数或非有限数。
    InvalidTolerance,
    /// 内置球/盒含非有限坐标、负半径或颠倒边界。
    InvalidShape,
    /// 支撑回调或工作坐标产生非有限数据。
    NonFiniteSupport,
}

impl fmt::Display for GjkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidTolerance => "GJK 接近容差必须有限且非负（m）",
            Self::InvalidShape => "GJK 内置形状的坐标或范围非法",
            Self::NonFiniteSupport => "GJK 支撑映射返回非有限坐标",
        })
    }
}

impl core::error::Error for GjkError {}
