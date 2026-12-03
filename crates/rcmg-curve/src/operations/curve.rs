//! 曲线公共能力合同；保守界由原表示 Owner 提供，未知不能冒充空曲线。
use rcmg_core::{FloatScalar, XYZ};

/// 原生参数曲线。区间界可选，不具备证书的合法曲线仍可求值和局部精化。
pub trait Curve<T: FloatScalar> {
    /// 原生参数处求值。
    fn evaluate(&self, parameter: T) -> XYZ<T>;
    /// 原生参数处的归一化切向。
    fn tangent(&self, parameter: T) -> XYZ<T>;
    /// 未归一化导数；默认差分限制在原生域内，不越界查询作者。
    fn derivative(&self, parameter: T) -> XYZ<T> {
        let (a, b) = self.parameter_range();
        let h = T::from_f32(1e-5);
        let lower = (parameter - h).max(a.min(b));
        let upper = (parameter + h).min(a.max(b));
        if lower == upper {
            return XYZ::new(T::zero(), T::zero(), T::zero());
        }
        (self.evaluate(upper) - self.evaluate(lower)) / (upper - lower)
    }
    /// 有限非零原生参数域，允许反向声明。
    fn parameter_range(&self) -> (T, T);
    /// 完整闭区间的保守世界坐标界，f64 端点禁止向内舍入。
    /// 界对应原曲线的数学表示，不承诺未认证求值器/三角函数的舍入误差。
    /// None 表示当前表示/预算没有证书；消费者必须保留未解决状态。
    fn conservative_bounds(&self, _range: (T, T)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        None
    }
}
