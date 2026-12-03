//! 求交合同：坐标容差与追踪步长使用调用者的空间单位，参数保留原生域。
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 有限交线上的三维点及两侧参数；不表示已经枚举所有交线分支。
#[derive(Debug, Clone)]
pub struct SurfaceSurfaceIntersection<T: FloatScalar> {
    /// 交线上的点。
    pub points: Vec<XYZ<T>>,
    /// 第一个曲面的参数。
    pub params1: Vec<(T, T)>,
    /// 第二个曲面的参数。
    pub params2: Vec<(T, T)>,
}

/// 两张曲面的原生参数种子。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceIntersectionSeed<T: FloatScalar> {
    /// 第一张曲面的 `(u, v)`。
    pub surface1: (T, T),
    /// 第二张曲面的 `(u, v)`。
    pub surface2: (T, T),
}

/// 经过三维残差复核的局部交点。
#[derive(Debug, Clone)]
pub struct CurveSurfaceIntersection<T: FloatScalar> {
    /// 原曲线求值点。
    pub point: XYZ<T>,
    /// 原曲线参数。
    pub curve_param: T,
    /// 原曲面参数。
    pub surface_param: (T, T),
}

/// 局部迭代失败不等价于几何不相交。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntersectionError {
    /// 非正容差/步长、零预算或无效参数区间。
    InvalidInput,
    /// 求值、导数或计算结果非有限。
    NonFinite,
    /// 种子在声明参数域外。
    OutsideDomain,
    /// 局部雅可比欠秩，包括需专门处理的相切、重合与退化。
    SingularJacobian,
    /// 有限迭代或回溯额度内没有达到残差要求。
    NoConvergence,
    /// 输出点存储容量无法取得，未发布部分追踪结果。
    Allocation,
    /// 采样或追踪请求超过显式预算。
    BudgetExceeded,
}

/// 有限追踪的终止原因，不能把点额度耗尽解释为整条交线完成。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceTraceTermination {
    /// 达到请求的采样点额度。
    PointBudget,
    /// 沿当前方向触及参数域边界。
    ParameterBoundary,
    /// 已验局部段之后发生精化失败；不能将这一段解释为完整分支。
    RefinementFailed(IntersectionError),
}

/// 单一方向、单一种子的局部追踪报告。
#[derive(Debug, Clone)]
pub struct SurfaceTraceReport<T: FloatScalar> {
    /// 所有发布点均经过两面及步进截面的残差核对。
    pub intersection: SurfaceSurfaceIntersection<T>,
    /// 正常终止的明确原因。
    pub termination: SurfaceTraceTermination,
}

/// 可微参数曲面；求交不从空间 XYZ 猜测 UV 的方向、范围或尺度。
pub trait Surface<T: FloatScalar> {
    /// 原生参数求值。
    fn evaluate(&self, u: T, v: T) -> XYZ<T>;
    /// 曲面法向。
    fn normal(&self, u: T, v: T) -> XYZ<T>;
    /// 有限参数域。默认保留原 API 的单位方形；角度/非归一化参数必须覆盖。
    fn parameter_range(&self) -> ((T, T), (T, T)) {
        ((T::zero(), T::one()), (T::zero(), T::one()))
    }
    /// 局部位置、U/V 导数；有错误模型的解析适配可保留其失败分类。
    fn differential(&self, u: T, v: T) -> Result<[XYZ<T>; 3], IntersectionError> {
        Ok([
            self.evaluate(u, v),
            self.derivative_u(u, v),
            self.derivative_v(u, v),
        ])
    }
    /// U 导数；默认在声明域内差分，已有解析导数的曲面应直接复用。
    fn derivative_u(&self, u: T, v: T) -> XYZ<T> {
        let (range, _) = self.parameter_range();
        let (a, b) = super::numeric::difference_interval(u, range);
        (self.evaluate(b, v) - self.evaluate(a, v)) / (b - a)
    }
    /// V 导数；边界使用单侧区间，不在域外调用原曲面。
    fn derivative_v(&self, u: T, v: T) -> XYZ<T> {
        let (_, range) = self.parameter_range();
        let (a, b) = super::numeric::difference_interval(v, range);
        (self.evaluate(u, b) - self.evaluate(u, a)) / (b - a)
    }
}
