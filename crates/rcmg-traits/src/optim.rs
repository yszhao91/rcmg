//! 优化 Traits
//!
//! 提供优化问题的抽象接口。

/// 目标函数 trait
///
/// 定义优化问题的目标函数。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::Objective;
///
/// struct QuadraticObjective;
///
/// impl Objective<f64> for QuadraticObjective {
///     type Hessian = f64;
///
///     fn evaluate(&self, x: &f64) -> f64 {
///         x * x
///     }
///
///     fn gradient(&self, x: &f64) -> f64 {
///         2.0 * x
///     }
///
///     fn hessian(&self, _x: &f64) -> f64 {
///         2.0
///     }
/// }
/// ```
pub trait Objective<T> {
    /// 目标函数类型（用于 Hessian 矩阵）
    type Hessian;

    /// 计算目标函数值
    fn evaluate(&self, x: &T) -> f64;

    /// 计算梯度
    fn gradient(&self, x: &T) -> T;

    /// 计算 Hessian 矩阵
    fn hessian(&self, x: &T) -> Self::Hessian;
}

/// 约束 trait
///
/// 定义优化问题的约束条件。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::Constraint;
///
/// struct BoxConstraint {
///     min: f64,
///     max: f64,
/// }
///
/// impl Constraint<f64> for BoxConstraint {
///     fn is_satisfied(&self, x: &f64) -> bool {
///         *x >= self.min && *x <= self.max
///     }
///
///     fn violation(&self, x: &f64) -> f64 {
///         if *x < self.min {
///             self.min - x
///         } else if *x > self.max {
///             x - self.max
///         } else {
///             0.0
///         }
///     }
///
///     fn project(&self, x: &f64) -> f64 {
///         x.max(self.min).min(self.max)
///     }
/// }
/// ```
pub trait Constraint<T> {
    /// 判断约束是否满足
    fn is_satisfied(&self, x: &T) -> bool;

    /// 计算约束违反程度（>= 0，0 表示满足约束）
    fn violation(&self, x: &T) -> f64;

    /// 将点投影到约束可行域
    fn project(&self, x: &T) -> T;
}

#[cfg(test)]
mod tests {
    use super::*;

    // 简单的二次目标函数
    struct QuadraticObjective {
        a: f64,
    }

    impl Objective<f64> for QuadraticObjective {
        type Hessian = f64;

        fn evaluate(&self, x: &f64) -> f64 {
            self.a * x * x
        }

        fn gradient(&self, x: &f64) -> f64 {
            2.0 * self.a * x
        }

        fn hessian(&self, _x: &f64) -> Self::Hessian {
            2.0 * self.a
        }
    }

    // 简单的盒约束
    struct BoxConstraint {
        min: f64,
        max: f64,
    }

    impl Constraint<f64> for BoxConstraint {
        fn is_satisfied(&self, x: &f64) -> bool {
            *x >= self.min && *x <= self.max
        }

        fn violation(&self, x: &f64) -> f64 {
            if *x < self.min {
                self.min - x
            } else if *x > self.max {
                x - self.max
            } else {
                0.0
            }
        }

        fn project(&self, x: &f64) -> f64 {
            if *x < self.min {
                self.min
            } else if *x > self.max {
                self.max
            } else {
                *x
            }
        }
    }

    #[test]
    fn test_objective() {
        let obj = QuadraticObjective { a: 2.0 };

        assert_eq!(obj.evaluate(&3.0), 18.0);
        assert_eq!(obj.gradient(&3.0), 12.0);
        assert_eq!(obj.hessian(&3.0), 4.0);
    }

    #[test]
    fn test_constraint() {
        let constraint = BoxConstraint {
            min: 0.0,
            max: 10.0,
        };

        assert!(constraint.is_satisfied(&5.0));
        assert!(!constraint.is_satisfied(&-1.0));
        assert!(!constraint.is_satisfied(&11.0));

        assert_eq!(constraint.violation(&5.0), 0.0);
        assert_eq!(constraint.violation(&-1.0), 1.0);
        assert_eq!(constraint.violation(&11.0), 1.0);

        assert_eq!(constraint.project(&5.0), 5.0);
        assert_eq!(constraint.project(&-1.0), 0.0);
        assert_eq!(constraint.project(&11.0), 10.0);
    }
}
