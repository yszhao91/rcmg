//! 曲线对搜索的数值预算、覆盖报告及明确失败语义。
use alloc::vec::Vec;
use core::fmt;
use rcmg_core::{FloatScalar, XYZ};

/// 残差已复验的候选交点；不单独证明邻域根的唯一性。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntersectionPoint<T: FloatScalar> {
    /// 世界长度单位下的交点坐标。
    pub point: XYZ<T>,
    /// 第一条曲线的原生参数。
    pub t1: T,
    /// 第二条曲线的原生参数（平面求交没有此值）。
    pub t2: Option<T>,
    /// 根据局部切向估计的接触分类。
    pub intersection_type: IntersectionType,
}

/// 交点的局部分类，不是重根阶数证书。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntersectionType {
    /// 横截。
    Transversal,
    /// 切向接近。
    Tangent,
    /// 重合。
    Overlap,
}

/// 原生参数与世界空间的预算分别配置，不混用单位。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveIntersectionOptions<T: FloatScalar, const N: usize = 2> {
    /// 世界长度单位的残差及交点覆盖误差。
    pub geometric_tolerance: T,
    /// N个曲线域各自原生参数单位的最小细分跨度；平面求交N=1，曲线对N=2。
    /// 零表示只受浮点可表示性限制。
    pub parameter_tolerance: [T; N],
    /// 最多访问的原生参数域数量，达到预算保留所有尚未解决的区域。
    pub maximum_regions: usize,
    /// 二叉细分最大深度，达到后不得据此判定无根。
    pub maximum_depth: usize,
    /// 每次原公共局部精化最多执行的迭代数。
    pub maximum_iterations: usize,
}

impl<T: FloatScalar, const N: usize> CurveIntersectionOptions<T, N> {
    /// 为指定几何误差建立有限默认工作预算；不抬高调用者的容差。
    pub fn new(geometric_tolerance: T) -> Self {
        Self {
            geometric_tolerance,
            parameter_tolerance: [T::zero(); N],
            maximum_regions: 16_384,
            maximum_depth: 80,
            maximum_iterations: 32,
        }
    }
}

/// 未解决区域为何不能被证明分离或被已发布交点覆盖。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnresolvedReason {
    /// 曲线适配没有提供整个参数区间的保守界。
    MissingConservativeBounds,
    /// 访问矩形预算耗尽。
    RegionBudget,
    /// 细分深度预算耗尽。
    DepthBudget,
    /// 参数阈值或浮点可表示性阻止继续细分。
    ParameterResolution,
    /// 已发布点之外仍存在无法覆盖的候选区域。
    UncertifiedCoverage,
    /// 旧自交分段入口未遍历的同段/相邻段范围。
    SelfIntersectionCoverage,
}

/// 原生参数域及未解决原因；调用方可以保留输入并提高预算重试。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnresolvedCurveRegion<T: FloatScalar, const N: usize = 2> {
    /// 各曲线的闭原生参数域；平面没有伪造的第二参数。
    pub ranges: [(T, T); N],
    /// 未能完成覆盖的原因。
    pub reason: UnresolvedReason,
}

/// 搜索证据。空间容差覆盖不声称互异根计数、相切阶数或重合区间拓扑认证。
#[derive(Debug, Clone, PartialEq)]
pub struct CurveIntersectionReport<T: FloatScalar, const N: usize = 2> {
    /// 原曲线残差满足请求误差的交点。
    pub intersections: Vec<IntersectionPoint<T>>,
    /// 没有分离或覆盖证据的参数区域；不得被解释为 Disjoint。
    pub unresolved: Vec<UnresolvedCurveRegion<T, N>>,
    /// 实际访问的矩形数量。
    pub visited_regions: usize,
}

impl<T: FloatScalar, const N: usize> CurveIntersectionReport<T, N> {
    /// 所有搜索区域已被保守排除或已发布交点在几何容差内覆盖。
    pub fn is_complete_within_tolerance(&self) -> bool {
        self.unresolved.is_empty()
    }
}

/// 输入或数值合同失效，不返回伪造的空交点列表。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveIntersectionError {
    /// 非有限/非正容差、无效参数域或零工作预算。
    InvalidInput,
    /// 适配器返回非有限或上下界倒置的保守盒。
    InvalidBounds,
    /// 原曲线求值、导数或公共精化发生非有限运算。
    NonFiniteEvaluation,
    /// 有限数据在当前标量类型的局部缩放或参数映射中不可表示。
    NumericalRange,
}

impl fmt::Display for CurveIntersectionError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::InvalidInput => "曲线求交输入或预算无效",
            Self::InvalidBounds => "曲线保守区间界无效",
            Self::NonFiniteEvaluation => "曲线求交求值或精化出现非有限结果",
            Self::NumericalRange => "曲线求交局部缩放超出当前标量可表示范围",
        })
    }
}
