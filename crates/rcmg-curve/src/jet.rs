//! 参数曲线的公共微分结果；计算和合法域由原曲线Owner负责。

use rcmg_core::XYZ;

/// 同一曲线、同一原生参数处的位置及前两阶导数。
///
/// `T`直接使用原生f32/f64或微分标量，默认f32保持已有消费者的数据精度。
/// 位置单位为m；导数相对于曲线声明的原生参数求导，分别为m/参数单位
/// 与m/参数单位²，不能把归一化切向或弧长导数混入本结果。
/// 本结构按值拥有三个原XYZ向量，无作者身份、缓存或隐藏转换。
/// 本体不额外分配；T可拥有梯度存储，Clone/Copy条件由T决定。
/// T中的变量微分与Jet所表示的原生曲线参数微分是不同层次，不能混用。
#[derive(Debug, Clone, Copy)]
pub struct CurveJet<T = f32> {
    /// 参数处的原曲线位置，单位m。
    pub point: XYZ<T>,
    /// 关于原生参数的一阶导数，未归一化。
    pub first: XYZ<T>,
    /// 关于同一原生参数的二阶导数。
    pub second: XYZ<T>,
}

impl<T: rcmg_traits::DifferentiableScalar> CurveJet<T> {
    /// 正则点的单位切向及曲率向量（1/m）。反向仅翻转切向。
    /// 先按一阶导数最大分量缩放，避免速度的四次方溢出。奇点不猜测切向。
    pub fn differential_frame(&self) -> Option<(XYZ<T>, XYZ<T>)> {
        use core::ops::Mul;
        let v = &self.first;
        let scale =
            v.x.value()
                .abs()
                .max(v.y.value().abs())
                .max(v.z.value().abs());
        if !scale.is_finite() || scale == 0.0 {
            return None;
        }
        let inv = T::constant(1.0 / scale);
        let scaled = v.clone().mul(inv.clone());
        let norm = scaled.clone().length_squared().sqrt();
        let unit = scaled.mul(T::constant(1.0) / norm.clone());
        let accel = self
            .second
            .clone()
            .mul(inv.clone())
            .mul(inv)
            .mul(T::constant(1.0) / (norm.clone() * norm));
        let k = unit.clone().cross(accel).cross(unit.clone());
        if [&unit, &k].iter().any(|v| {
            !v.x.value().is_finite() || !v.y.value().is_finite() || !v.z.value().is_finite()
        }) {
            return None;
        }
        Some((unit, k))
    }
}
