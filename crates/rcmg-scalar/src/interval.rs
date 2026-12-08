//! 使用向外舍入的保守 `f64` 区间算术。

mod trigonometry;

/// 区间构造或运算错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntervalError {
    /// 输入边界或扩张量包含 NaN。
    NaN,
    /// 区间下界大于上界，或扩张量为负数。
    ReversedBounds,
    /// 除数区间包含零，无法表示为单个闭区间结果。
    DivisionByZeroInterval,
}

/// 闭区间 `[lower, upper]`，所有基本运算保证包含真实结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval64 {
    lower: f64,
    upper: f64,
}

impl Interval64 {
    /// 创建闭区间。允许无穷边界，但拒绝 NaN 和反向边界。
    pub fn new(lower: f64, upper: f64) -> Result<Self, IntervalError> {
        if lower.is_nan() || upper.is_nan() {
            Err(IntervalError::NaN)
        } else if lower > upper {
            Err(IntervalError::ReversedBounds)
        } else {
            Ok(Self { lower, upper })
        }
    }
    /// 创建退化点区间。
    pub fn point(value: f64) -> Result<Self, IntervalError> {
        Self::new(value, value)
    }
    /// 整个扩展实数区间。
    pub const fn entire() -> Self {
        Self {
            lower: f64::NEG_INFINITY,
            upper: f64::INFINITY,
        }
    }
    /// 下界。
    pub const fn lower(self) -> f64 {
        self.lower
    }
    /// 上界。
    pub const fn upper(self) -> f64 {
        self.upper
    }
    /// 是否包含给定数。
    pub fn contains(self, value: f64) -> bool {
        !value.is_nan() && value >= self.lower && value <= self.upper
    }
    /// 是否包含零。
    pub fn contains_zero(self) -> bool {
        self.lower <= 0.0 && self.upper >= 0.0
    }
    /// 区间宽度。
    pub fn width(self) -> f64 {
        self.upper - self.lower
    }
    /// 有限端点时中点保持在原区间内，避免大数溢出与次正规数先除二造成的下溢。
    /// 对向无穷的中点按IEEE返回NaN；不把无界区间伪装成有限中心。
    pub fn midpoint(self) -> f64 {
        self.lower.midpoint(self.upper)
    }
    /// 两区间的最小包络。
    pub fn hull(self, other: Self) -> Self {
        Self {
            lower: self.lower.min(other.lower),
            upper: self.upper.max(other.upper),
        }
    }
    /// 两区间交集。
    pub fn intersection(self, other: Self) -> Option<Self> {
        let lower = self.lower.max(other.lower);
        let upper = self.upper.min(other.upper);
        (lower <= upper).then_some(Self { lower, upper })
    }
    /// 保守区间加法。无穷端点的未定义组合返回整个区间。
    pub fn add_outward(self, other: Self) -> Self {
        Self::outward_bounds(self.lower + other.lower, self.upper + other.upper)
    }
    /// 保守区间减法。无穷端点的未定义组合返回整个区间。
    pub fn sub_outward(self, other: Self) -> Self {
        Self::outward_bounds(self.lower - other.upper, self.upper - other.lower)
    }
    /// 保守区间乘法。
    pub fn mul_outward(self, other: Self) -> Self {
        let values = [
            self.lower * other.lower,
            self.lower * other.upper,
            self.upper * other.lower,
            self.upper * other.upper,
        ];
        if values.iter().any(|v| v.is_nan()) {
            return Self::entire();
        }
        let lower = values.iter().copied().fold(f64::INFINITY, f64::min);
        let upper = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Self {
            lower: next_down(lower),
            upper: next_up(upper),
        }
    }
    /// 保守区间除法。除数跨零时返回显式错误。
    pub fn div_outward(self, other: Self) -> Result<Self, IntervalError> {
        if other.contains_zero() {
            return Err(IntervalError::DivisionByZeroInterval);
        }
        Ok(self.mul_outward(Self {
            lower: next_down(1.0 / other.upper),
            upper: next_up(1.0 / other.lower),
        }))
    }
    /// 保守平方区间。
    pub fn square(self) -> Self {
        if self.contains_zero() {
            let magnitude = self.lower.abs().max(self.upper.abs());
            Self {
                lower: 0.0,
                upper: next_up(magnitude * magnitude),
            }
        } else {
            let a = self.lower * self.lower;
            let b = self.upper * self.upper;
            Self {
                lower: next_down(a.min(b)),
                upper: next_up(a.max(b)),
            }
        }
    }
    /// 按给定量向两侧扩张；无穷扩张返回整个区间。
    pub fn inflate(self, amount: f64) -> Result<Self, IntervalError> {
        if amount.is_nan() {
            return Err(IntervalError::NaN);
        }
        if amount < 0.0 {
            return Err(IntervalError::ReversedBounds);
        }
        Ok(Self::outward_bounds(
            self.lower - amount,
            self.upper + amount,
        ))
    }

    /// 与乘法一致：未定义扩展实数端点只可放宽包围，不能制造NaN区间。
    fn outward_bounds(lower: f64, upper: f64) -> Self {
        if lower.is_nan() || upper.is_nan() {
            Self::entire()
        } else {
            Self {
                lower: next_down(lower),
                upper: next_up(upper),
            }
        }
    }
}

fn next_up(value: f64) -> f64 {
    if value.is_nan() || value == f64::INFINITY {
        return value;
    }
    if value == 0.0 {
        return f64::from_bits(1);
    }
    let bits = value.to_bits();
    f64::from_bits(if value > 0.0 { bits + 1 } else { bits - 1 })
}
fn next_down(value: f64) -> f64 {
    if value.is_nan() || value == f64::NEG_INFINITY {
        return value;
    }
    if value == 0.0 {
        return -f64::from_bits(1);
    }
    let bits = value.to_bits();
    f64::from_bits(if value > 0.0 { bits - 1 } else { bits + 1 })
}

impl core::fmt::Display for IntervalError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::NaN => "区间边界不能是 NaN",
            Self::ReversedBounds => "区间下界不能大于上界",
            Self::DivisionByZeroInterval => "除数区间包含零",
        })
    }
}

impl core::ops::Add for Interval64 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self.add_outward(rhs)
    }
}

impl core::ops::Sub for Interval64 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.sub_outward(rhs)
    }
}

impl core::ops::Mul for Interval64 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        self.mul_outward(rhs)
    }
}

impl core::ops::Div for Interval64 {
    type Output = Result<Self, IntervalError>;

    fn div(self, rhs: Self) -> Self::Output {
        self.div_outward(rhs)
    }
}
