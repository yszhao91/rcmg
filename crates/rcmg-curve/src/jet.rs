//! 参数曲线的公共微分结果；计算和合法域由原曲线Owner负责。

use rcmg_core::{FloatScalar, XYZ};

/// 同一曲线、同一原生参数处的位置及前两阶导数。
///
/// `T`直接使用原生f32/f64，默认f32保持已有消费者的数据精度。
/// 位置单位为m；导数相对于曲线声明的原生参数求导，分别为m/参数单位
/// 与m/参数单位²，不能把归一化切向或弧长导数混入本结果。
/// 本结构按值拥有三个向量，无作者身份、缓存、分配或隐藏的标量转换。
#[derive(Debug, Clone, Copy)]
pub struct CurveJet<T: FloatScalar = f32> {
    /// 参数处的原曲线位置，单位m。
    pub point: XYZ<T>,
    /// 关于原生参数的一阶导数，未归一化。
    pub first: XYZ<T>,
    /// 关于同一原生参数的二阶导数。
    pub second: XYZ<T>,
}
