//! 闭合有向Line边界的真实面积包围；坐标/算术都复用原Interval64。
use rcmg_scalar::{Expansion64, Interval64};

/// 有向面积区间无法取得有限输入/结果资格。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineAreaError {
    /// 任一端点区间含无穷边界。
    NonFiniteInput,
    /// 运算结果超出有限f64区间表示。
    NumericRange,
}

/// 对已获证的闭合有向Line边集合包围真实面积，含负向与多个闭环；不作tol删环。
///
/// 调用方必须已证明边界闭合及共享端点同一性，各box包围相应真实端点；本核不授权身份。
/// 首界下端点仅作固定f64平移参考，闭边界面积不因任意固定平移改变；不是模型点或中点猜值。
/// 返回区间可包含零，调用者不得把它当作正/负或真实退化证书；空净边界返回严格零。
/// 单次O(E)遍历、无堆分配；单位是输入长度的平方，非有限/溢出明确拒绝。
pub fn oriented_line_area_interval(
    segments: impl IntoIterator<Item = ([Interval64; 2], [Interval64; 2])>,
) -> Result<Interval64, LineAreaError> {
    let mut anchor = None;
    let mut sum = Interval64::point(0.).expect("有限常量");
    for (from, to) in segments {
        if from.into_iter().chain(to).any(|v| !finite(v)) {
            return Err(LineAreaError::NonFiniteInput);
        }
        let origin = *anchor.get_or_insert_with(|| {
            from.map(|v| Interval64::point(v.lower()).expect("已核有限下界"))
        });
        let a: [Interval64; 2] = core::array::from_fn(|i| from[i] - origin[i]);
        let b: [Interval64; 2] = core::array::from_fn(|i| to[i] - origin[i]);
        sum = sum + (a[0] * b[1] - a[1] * b[0]);
        if !finite(sum) {
            return Err(LineAreaError::NumericRange);
        }
    }
    if anchor.is_none() {
        return Ok(sum);
    }
    // 乘精确二分之一仍由原区间算术包围，不取端点平均。
    let area = sum * Interval64::point(0.5).expect("有限常量");
    if !finite(area) {
        return Err(LineAreaError::NumericRange);
    }
    Ok(area)
}
fn finite(value: Interval64) -> bool {
    value.lower().is_finite() && value.upper().is_finite()
}

#[cfg(test)]
mod tests;

/// 对所给有限f32有向Line边集合计算精确代数面积（已除2）；调用方须证明边界闭合。
///
/// 结果只对应所给离散f32数据：可用于该离散环的精确符号，不授权作者身份/拓扑或真实有理域替换。
/// 若作为真实有理交点区域的精确面积oracle，Topo仍须先证明同source/真实端口相消还原原全域Line；
/// 不能用新RN节点的离散面积冒充真实区域面积或改写其报告值。
/// 复用Expansion64精确叉积累加，允许反向/多个闭环；单位为输入长度平方。
/// 单项二阶格点至少2^-298、绝对值小于2^259；除2仍在f64正规域，有限边数由调用方容量约束。
/// 每步核有限结果，不改旧Polygon2::area近似合同，不含任何f32中点/舍入策略。
pub fn oriented_line_area_exact_f32(
    segments: impl IntoIterator<Item = ([f32; 2], [f32; 2])>,
) -> Result<Expansion64, LineAreaError> {
    let mut sum = Expansion64::scalar(0.);
    for (from, to) in segments {
        if from.into_iter().chain(to).any(|v| !v.is_finite()) {
            return Err(LineAreaError::NonFiniteInput);
        }
        let exact = |v: f32| Expansion64::scalar(f64::from(v));
        let cross = exact(from[0])
            .mul(&exact(to[1]))
            .sub(&exact(from[1]).mul(&exact(to[0])));
        sum = sum.add(&cross);
        if sum.components().iter().any(|v| !v.is_finite()) {
            return Err(LineAreaError::NumericRange);
        }
    }
    Ok(sum.mul(&Expansion64::scalar(0.5)))
}

#[cfg(test)]
mod tie_tests;
