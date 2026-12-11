//! 冻结节点/权重的借用准备视图；只投影活动控制点，复用原有理求值/导数内核。
use rcmg_core::{FloatScalar, XYZ};
use rcmg_traits::DifferentiableScalar;

/// 冻结系数布局拒绝；不涉及宿主实体或曲线编辑权限。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NurbsLayoutError {
    /// 控制数量、次数或数组长度不一致。
    InvalidLayout,
    /// 节点/权重非有限，节点非单调或权重非正。
    InvalidCoefficient,
    /// 原生节点域为空。
    EmptyDomain,
}

/// 一次投影的失败；源读取/取消错误保持原E，不提供部分Jet。
#[derive(Debug, Clone)]
pub enum NurbsProjectionError<E> {
    /// 查询参数非有限。
    NonFiniteParameter,
    /// 累计估算工作超过调用方容量，或工作计数溢出。
    WorkBudget,
    /// 原控制点提供者拒绝，含原始控制下标和原错误。
    Source { index: usize, error: E },
    /// 读取的原控制点当前值非有限。
    NonFiniteControl(usize),
    /// 位置或原生参数导数超出工作标量范围。
    ArithmeticRange,
}

/// 借用同一不可变节点/权重快照的已验证布局，不保存控制网或第二作者。
///
/// K为原生f32/f64；位置m，节点/参数沿所属曲线的原生参数单位，权重无量纲。
/// 构造O(节点数+权重数)/无分配。查询仅读取degree+1个原控制点，
/// 暂存O(degree)、计算O(degree²)，标量自身梯度成本另计。
/// 原系数修改须重建；原控制下标只对提供者相应快照有效。
#[derive(Debug, Clone, Copy)]
pub struct FrozenNurbsView<'a, K> {
    count: usize,
    degree: usize,
    knots: &'a [K],
    weights: &'a [K],
    closed: bool,
}

impl<'a, K: FloatScalar> FrozenNurbsView<'a, K> {
    /// 原控制点提供者的索引数量，不能当作其它作者/重建后的稳定身份。
    pub fn control_count(&self) -> usize {
        self.count
    }
    /// 已验证的原生参数域；单位沿所属曲线声明。
    pub fn parameter_range(&self) -> (K, K) {
        (self.knots[self.degree], self.knots[self.count])
    }
    /// 校验借用系数；不遍历或复制控制点。提供者须保持相同count/身份域。
    pub fn new(
        count: usize,
        degree: usize,
        knots: &'a [K],
        weights: &'a [K],
        closed: bool,
    ) -> Result<Self, NurbsLayoutError> {
        if count == 0
            || degree >= count
            || weights.len() != count
            || count.checked_add(degree).and_then(|n| n.checked_add(1)) != Some(knots.len())
        {
            return Err(NurbsLayoutError::InvalidLayout);
        }
        if knots.iter().any(|v| !v.value().is_finite())
            || knots.windows(2).any(|p| p[0] > p[1])
            || weights
                .iter()
                .any(|v| !v.value().is_finite() || v.value() <= 0.0)
        {
            return Err(NurbsLayoutError::InvalidCoefficient);
        }
        if knots[degree] >= knots[count] {
            return Err(NurbsLayoutError::EmptyDomain);
        }
        Ok(Self {
            count,
            degree,
            knots,
            weights,
            closed,
        })
    }

    /// 按原生参数求Jet；开放域夹域，闭合域取当前周期分支。
    /// maximum_work为保守逻辑工作容量，不是字节/墙钟承诺。源回调可拒绝或取消。
    pub fn jet_with<S: DifferentiableScalar, E>(
        &self,
        parameter: S,
        maximum_work: usize,
        mut point: impl FnMut(usize) -> Result<XYZ<S>, E>,
    ) -> Result<crate::CurveJet<S>, NurbsProjectionError<E>> {
        if !parameter.value().is_finite() {
            return Err(NurbsProjectionError::NonFiniteParameter);
        }
        let needed = self
            .degree
            .checked_add(1)
            .and_then(|n| n.checked_mul(n))
            .and_then(|n| n.checked_mul(16))
            .and_then(|n| n.checked_add(128))
            .ok_or(NurbsProjectionError::WorkBudget)?;
        if needed > maximum_work {
            return Err(NurbsProjectionError::WorkBudget);
        }
        let parameter = crate::parametric::parameter_in_domain(
            (
                S::constant(self.knots[self.degree].value()),
                S::constant(self.knots[self.count].value()),
            ),
            self.closed,
            parameter,
        );
        let span = crate::spline_basis::knot_span_by(
            self.count,
            self.degree,
            |i| self.knots[i].value(),
            parameter.value(),
        );
        let first = span - self.degree;
        let mut points = alloc::vec::Vec::with_capacity(self.degree + 1);
        for index in first..=span {
            let p = point(index).map_err(|error| NurbsProjectionError::Source { index, error })?;
            if !p.x.value().is_finite() || !p.y.value().is_finite() || !p.z.value().is_finite() {
                return Err(NurbsProjectionError::NonFiniteControl(index));
            }
            points.push(p);
        }
        // 只投影当前span的局部系数，不能复制4096点等完整控制网来计算一个样本。
        let knots: alloc::vec::Vec<_> = self.knots[first..=span + self.degree + 1]
            .iter()
            .map(|v| S::constant(v.value()))
            .collect();
        let weights: alloc::vec::Vec<_> = self.weights[first..=span]
            .iter()
            .map(|v| S::constant(v.value()))
            .collect();
        let jet = super::rational_jet(&points, &weights, &knots, self.degree, parameter);
        if [&jet.point, &jet.first, &jet.second].into_iter().any(|p| {
            !p.x.value().is_finite() || !p.y.value().is_finite() || !p.z.value().is_finite()
        }) {
            return Err(NurbsProjectionError::ArithmeticRange);
        }
        Ok(jet)
    }
}
