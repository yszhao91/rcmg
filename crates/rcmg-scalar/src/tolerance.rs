//! CAD 与工程计算统一使用的尺度感知容差契约。

/// 带容差比较的三态结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    /// 左值严格小于右值，且差异超过容差。
    Less,
    /// 两个值在当前容差上下文中等价。
    Equivalent,
    /// 左值严格大于右值，且差异超过容差。
    Greater,
}

/// 容差构造错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToleranceError {
    /// 至少一个容差参数不是有限数。
    NonFinite,
    /// 绝对容差不是严格正数。
    NonPositiveAbsolute,
    /// 相对容差为负数。
    NegativeRelative,
    /// 角度容差不在 `(0, pi)` 内。
    InvalidAngular,
    /// 参数域容差不是严格正数。
    InvalidParametric,
}

/// 同时描述绝对、相对、角度和参数域容差。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tolerance {
    absolute: f64,
    relative: f64,
    angular: f64,
    parametric: f64,
}

impl Tolerance {
    /// 创建经过完整校验的容差上下文。
    pub fn new(
        absolute: f64,
        relative: f64,
        angular: f64,
        parametric: f64,
    ) -> Result<Self, ToleranceError> {
        if [absolute, relative, angular, parametric]
            .iter()
            .any(|v| !v.is_finite())
        {
            return Err(ToleranceError::NonFinite);
        }
        if absolute <= 0.0 {
            return Err(ToleranceError::NonPositiveAbsolute);
        }
        if relative < 0.0 {
            return Err(ToleranceError::NegativeRelative);
        }
        if angular <= 0.0 || angular >= core::f64::consts::PI {
            return Err(ToleranceError::InvalidAngular);
        }
        if parametric <= 0.0 {
            return Err(ToleranceError::InvalidParametric);
        }
        Ok(Self {
            absolute,
            relative,
            angular,
            parametric,
        })
    }

    /// 创建适合以米和弧度为内部单位的机械 CAD 缺省策略。
    pub fn mechanical_cad(model_scale: f64) -> Result<Self, ToleranceError> {
        if !model_scale.is_finite() {
            return Err(ToleranceError::NonFinite);
        }
        let scale = model_scale.abs().max(1.0e-6);
        Self::new((scale * 1.0e-9).max(1.0e-12), 1.0e-12, 1.0e-10, 1.0e-12)
    }

    /// 绝对长度容差。
    pub const fn absolute(self) -> f64 {
        self.absolute
    }
    /// 相对容差。
    pub const fn relative(self) -> f64 {
        self.relative
    }
    /// 角度容差，单位为弧度。
    pub const fn angular(self) -> f64 {
        self.angular
    }
    /// 无量纲参数域容差。
    pub const fn parametric(self) -> f64 {
        self.parametric
    }

    /// 根据两个量值的尺度计算比较阈值。
    pub fn threshold(self, left: f64, right: f64) -> f64 {
        self.absolute + self.relative * left.abs().max(right.abs())
    }
    /// 判断两个有限标量是否在统一容差内等价。
    pub fn equivalent(self, left: f64, right: f64) -> bool {
        left.is_finite() && right.is_finite() && (left - right).abs() <= self.threshold(left, right)
    }
    /// 返回稳定的三态比较结果。非有限数不被视为等价。
    pub fn compare(self, left: f64, right: f64) -> Comparison {
        if self.equivalent(left, right) {
            Comparison::Equivalent
        } else if left < right {
            Comparison::Less
        } else {
            Comparison::Greater
        }
    }
    /// 判断长度是否可视为零。
    pub fn length_is_zero(self, value: f64) -> bool {
        value.is_finite() && value.abs() <= self.absolute
    }
    /// 判断平方距离是否在长度容差内，避免调用平方根。
    pub fn squared_distance_is_zero(self, value: f64) -> bool {
        value.is_finite() && value >= 0.0 && value <= self.absolute * self.absolute
    }
    /// 判断角度差是否在周期归一化后等价。
    pub fn angle_equivalent(self, left: f64, right: f64) -> bool {
        if !left.is_finite() || !right.is_finite() {
            return false;
        }
        shortest_angular_delta(left, right).abs() <= self.angular
    }
    /// 判断参数域值是否等价。
    pub fn parameter_equivalent(self, left: f64, right: f64) -> bool {
        left.is_finite()
            && right.is_finite()
            && (left - right).abs() <= self.parametric + self.relative * left.abs().max(right.abs())
    }
}

/// 先分别约化两个角度，再计算 `[-pi, pi]` 内的最短有向差。
///
/// 分别约化可避免两个有限大角直接相减时溢出，同时保留完整 `f64` 周期余数精度。
fn shortest_angular_delta(left: f64, right: f64) -> f64 {
    let pi = core::f64::consts::PI;
    let tau = 2.0 * pi;
    let mut delta = libm::fmod(left, tau) - libm::fmod(right, tau);
    if delta > pi {
        delta -= tau;
    } else if delta < -pi {
        delta += tau;
    }
    delta
}

impl core::fmt::Display for ToleranceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::NonFinite => "容差参数必须为有限数",
            Self::NonPositiveAbsolute => "绝对容差必须为正数",
            Self::NegativeRelative => "相对容差不能为负数",
            Self::InvalidAngular => "角度容差必须位于 (0, pi)",
            Self::InvalidParametric => "参数域容差必须为正数",
        })
    }
}
