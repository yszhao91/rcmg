//! B样条与NURBS共用的原生节点域定位及局部基函数。
use alloc::{vec, vec::Vec};
use rcmg_traits::DifferentiableScalar;

/// 定位原生参数的非零单侧区间，供曲线及张量积曲面共用。
///
/// 调用者须保证count>degree、节点数=count+degree+1、节点有限非降序，
/// 原生域`[knots[degree],knots[count]]`非零，parameter有限。
/// 域内返回所属span，有限域外选择最近的非零端span供已有延拓入口使用；
/// 是否允许域外求值由作者入口决定，本函数不会把参数夹回原生域。
/// K允许借用原f32节点并在读出时提升到f64，只用于比较、不复制节点数组。
/// 不分配；在已有作者准入后调用，非法布局可能越界，不能当作checked构造器。
pub fn knot_span<T: Copy + PartialOrd, K: Copy + Into<T>>(
    count: usize,
    degree: usize,
    knots: &[K],
    parameter: T,
) -> usize {
    knot_span_by(count, degree, |i| knots[i].into(), parameter)
}

/// 从原节点的借用投影定位span；同一二分正文支持非Copy微分节点的当前值。
/// 前置布局/有限性与`knot_span`相同；回调须读取同一快照，不能改变节点次序。
/// 不复制整条节点数组，调用次数为对数级；回调成本及梯度存储由调用方管理。
pub fn knot_span_by<T: Copy + PartialOrd>(
    count: usize,
    degree: usize,
    mut knot: impl FnMut(usize) -> T,
    parameter: T,
) -> usize {
    // 原生端点可能位于一串重复节点中；必须选择域内具有非零宽度的单侧span。
    if parameter >= knot(count) {
        let end = knot(count);
        let (mut low, mut high) = (degree, count);
        while low < high {
            let middle = low + (high - low) / 2;
            if knot(middle) < end {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        return low - 1;
    }
    let start = knot(degree);
    let target = if parameter < start { start } else { parameter };
    let (mut low, mut high) = (degree, count);
    while low + 1 < high {
        let middle = low + (high - low) / 2;
        if knot(middle) <= target {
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
pub fn local_basis<T: DifferentiableScalar, K: Clone + Into<T>>(
    span: usize,
    degree: usize,
    knots: &[K],
    parameter: T,
) -> Vec<T> {
    basis_recurrence(degree, T::constant(0.0), T::constant(1.0), |column, row| {
        let left = parameter.clone() - knots[span + 1 - column + row].clone().into();
        let right = knots[span + row + 1].clone().into() - parameter.clone();
        let denominator = right.clone() + left.clone();
        // 原浮点求值保持同一算序；区间策略可使用不发生相关性抵消的节点差。
        if denominator.value() == 0.0 {
            (T::constant(0.0), T::constant(0.0))
        } else {
            (right / denominator.clone(), left / denominator)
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
    V: Clone + core::ops::Add<Output = V> + core::ops::Mul<Output = V>,
{
    basis_accumulation(degree, zero, one, |column, row, previous| {
        let (right, left) = ratios(column, row);
        (previous.clone() * right, previous * left)
    })
}

/// 唯一局部基递推遍历，支持非Copy自动微分标量。
///
/// degree须在调用方验证过的节点布局/容量内；zero/one分别为标量0/1。
/// contributions按(column=1..degree,row=0..column)取得上一层值，
/// 返回当前节点的右、左加权贡献；它负责原生节点映射、零宽判定及乘除算序。
/// 本函数只执行一次局部三角递推：degree*(degree+1)/2次策略调用，
/// O(degree²)时间和O(degree)暂存；标量自身的梯度分配成本另计。
/// 不选择span、不夹参数、不校验节点或证明微分在重复节点处存在。
/// 分支应按当前数值决定，导数只描述该单侧分支，不是跨节点光滑保证。
pub fn basis_accumulation<V>(
    degree: usize,
    zero: V,
    one: V,
    mut contributions: impl FnMut(usize, usize, V) -> (V, V),
) -> Vec<V>
where
    V: Clone + core::ops::Add<Output = V>,
{
    let mut values = vec![zero.clone(); degree + 1];
    values[0] = one;
    for column in 1..=degree {
        let mut saved = zero.clone();
        for (row, value) in values.iter_mut().enumerate().take(column) {
            let previous = value.clone();
            let (right, left) = contributions(column, row, previous);
            *value = saved + right;
            saved = left;
        }
        values[column] = saved;
    }
    values
}
