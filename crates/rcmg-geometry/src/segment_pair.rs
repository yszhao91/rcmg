//! 有限线段最近点对的唯一计算核与显式误差检查。
//!
//! 原泛型入口保持 `XYZ<T>` 和标量类型，不持有任何作者、缓存或状态。
//! 近乎平行时最近参数可能不唯一；误差合同针对距离，不认证拓扑相交。

mod certificate;
mod checked;
mod kernel;

pub use checked::{CheckedSegmentPair, SegmentPairError, closest_segment_pair_checked};
pub use kernel::closest_segment_pair;

use rcmg_core::XYZ;

/// 线段的局部 `[0,1]` 参数、近似最近点及其平方距离。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentClosestPair<T = f32> {
    /// 第一、第二条线段的局部参数。
    pub parameters: [T; 2],
    /// 按同样顺序返回的点，使用原坐标及单位。
    pub points: [XYZ<T>; 2],
    /// 近似点对的平方距离，单位为输入长度的平方。
    pub squared_distance: T,
}
