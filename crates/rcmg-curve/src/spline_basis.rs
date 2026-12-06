//! B样条与NURBS共用的原生节点域定位及局部基函数。
use alloc::{vec, vec::Vec};
use rcmg_core::FloatScalar;

/// 定位原生参数的非零单侧区间，供曲线及张量积曲面共用。
///
/// 调用者须保证count>degree、节点数=count+degree+1、节点有限非降序，
/// 原生域[knots[degree],knots[count]]非零，parameter有限。
/// 域内返回所属span，有限域外选择最近的非零端span供已有延拓入口使用；
/// 是否允许域外求值由作者入口决定，本函数不会把参数夹回原生域。
/// 不分配；在已有作者准入后调用，非法布局可能越界，不能当作checked构造器。
pub fn knot_span<T: FloatScalar>(count: usize, degree: usize, knots: &[T], parameter: T) -> usize {
    // 原生端点可能位于一串重复节点中；必须选择域内具有非零宽度的单侧span。
    if parameter >= knots[count] {
        let end = knots[count];
        let (mut low, mut high) = (degree, count);
        while low < high {
            let middle = low + (high - low) / 2;
            if knots[middle] < end {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        return low - 1;
    }
    let target = parameter.max(knots[degree]);
    let (mut low, mut high) = (degree, count);
    while low + 1 < high {
        let middle = low + (high - low) / 2;
        if knots[middle] <= target {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// 计算给定非零span上的degree+1个局部B样条基函数。
///
/// 节点满足knot_span的合法布局，span须能覆盖所需左右degree个节点。
/// K允许将借用的f32节点在读出时扩宽为f64，不复制整条曲面节点数组。
/// 时间O(degree²)、暂存O(degree)，零宽节点项取0，非零窄域不以epsilon截断。
pub fn local_basis<T: FloatScalar, K: Copy + Into<T>>(
    span: usize,
    degree: usize,
    knots: &[K],
    parameter: T,
) -> Vec<T> {
    basis_recurrence(degree, T::zero(), T::one(), |column, row| {
        let left = parameter - knots[span + 1 - column + row].into();
        let right = knots[span + row + 1].into() - parameter;
        let denominator = right + left;
        // 原浮点求值保持同一算序；区间策略可使用不发生相关性抵消的节点差。
        if denominator == T::zero() {
            (T::zero(), T::zero())
        } else {
            (right / denominator, left / denominator)
        }
    })
}

/// 数值与向外区间共用同一个局部基函数递推；比例算子负责其数值策略。
pub(crate) fn basis_recurrence<V>(
    degree: usize,
    zero: V,
    one: V,
    mut ratios: impl FnMut(usize, usize) -> (V, V),
) -> Vec<V>
where
    V: Copy + core::ops::Add<Output = V> + core::ops::Mul<Output = V>,
{
    basis_accumulation(degree, zero, one, |column, row, previous| {
        let (right, left) = ratios(column, row);
        (previous * right, previous * left)
    })
}

/// 唯一局部基递推遍历；策略负责零分母门槛及乘除算序，保原消费者数值合同。
pub(crate) fn basis_accumulation<V>(
    degree: usize,
    zero: V,
    one: V,
    mut contributions: impl FnMut(usize, usize, V) -> (V, V),
) -> Vec<V>
where
    V: Copy + core::ops::Add<Output = V>,
{
    let mut values = vec![zero; degree + 1];
    values[0] = one;
    for column in 1..=degree {
        let mut saved = zero;
        for (row, value) in values.iter_mut().enumerate().take(column) {
            let previous = *value;
            let (right, left) = contributions(column, row, previous);
            *value = saved + right;
            saved = left;
        }
        values[column] = saved;
    }
    values
}
