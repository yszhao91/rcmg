//! 原精度合同选择；不额外创建标量类型、向量或计算后端。
use rcmg_core::XYZ;
use rcmg_traits::DifferentiableScalar;

/// 普通实数与AD复用Core缩放范数；合法小/大向量不先作可能溢出的平方。
pub(super) fn length<T: DifferentiableScalar>(value: XYZ<T>) -> T {
    rcmg_core::reduction::norm([value.x, value.y, value.z].into_iter())
}
