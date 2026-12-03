//! 表达式系统
//!
//! 支持参数驱动的表达式计算。

use super::parameter::{ParameterId, ParameterTable};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// 表达式错误
#[derive(Debug, Clone)]
pub enum ExpressionError {
    /// 参数未找到
    ParameterNotFound(ParameterId),
    /// 类型不匹配
    TypeMismatch(String),
    /// 除零错误
    DivisionByZero,
    /// 语法错误
    SyntaxError(String),
    /// 求值错误
    EvaluationError(String),
}

impl fmt::Display for ExpressionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ParameterNotFound(id) => write!(f, "Parameter not found: {:?}", id),
            Self::TypeMismatch(msg) => write!(f, "Type mismatch: {}", msg),
            Self::DivisionByZero => write!(f, "Division by zero"),
            Self::SyntaxError(msg) => write!(f, "Syntax error: {}", msg),
            Self::EvaluationError(msg) => write!(f, "Evaluation error: {}", msg),
        }
    }
}

/// 表达式节点
#[derive(Debug, Clone)]
pub enum Expression {
    /// 常量
    Constant(f64),
    /// 参数引用
    Parameter(ParameterId),
    /// 加法
    Add(Box<Expression>, Box<Expression>),
    /// 减法
    Subtract(Box<Expression>, Box<Expression>),
    /// 乘法
    Multiply(Box<Expression>, Box<Expression>),
    /// 除法
    Divide(Box<Expression>, Box<Expression>),
    /// 取负
    Negate(Box<Expression>),
    /// 幂运算
    Power(Box<Expression>, Box<Expression>),
    /// 平方根
    Sqrt(Box<Expression>),
    /// 正弦
    Sin(Box<Expression>),
    /// 余弦
    Cos(Box<Expression>),
    /// 正切
    Tan(Box<Expression>),
    /// 绝对值
    Abs(Box<Expression>),
}

impl Expression {
    /// 创建常量表达式
    pub fn constant(value: f64) -> Self {
        Self::Constant(value)
    }

    /// 创建参数引用表达式
    pub fn parameter(id: ParameterId) -> Self {
        Self::Parameter(id)
    }

    /// 创建加法表达式
    #[expect(
        clippy::should_implement_trait,
        reason = "显式构造器是参数表达式 DSL 的稳定序列化 API"
    )]
    pub fn add(left: Expression, right: Expression) -> Self {
        Self::Add(Box::new(left), Box::new(right))
    }

    /// 创建减法表达式
    pub fn subtract(left: Expression, right: Expression) -> Self {
        Self::Subtract(Box::new(left), Box::new(right))
    }

    /// 创建乘法表达式
    pub fn multiply(left: Expression, right: Expression) -> Self {
        Self::Multiply(Box::new(left), Box::new(right))
    }

    /// 创建除法表达式
    pub fn divide(left: Expression, right: Expression) -> Self {
        Self::Divide(Box::new(left), Box::new(right))
    }

    /// 求值
    pub fn evaluate(&self, params: &ParameterTable) -> Result<f64, ExpressionError> {
        match self {
            Self::Constant(v) => Ok(*v),
            Self::Parameter(id) => {
                let param = params
                    .get(*id)
                    .ok_or(ExpressionError::ParameterNotFound(*id))?;
                param
                    .value
                    .as_f64()
                    .ok_or_else(|| ExpressionError::TypeMismatch("Expected numeric value".into()))
            }
            Self::Add(left, right) => {
                let l = left.evaluate(params)?;
                let r = right.evaluate(params)?;
                Ok(l + r)
            }
            Self::Subtract(left, right) => {
                let l = left.evaluate(params)?;
                let r = right.evaluate(params)?;
                Ok(l - r)
            }
            Self::Multiply(left, right) => {
                let l = left.evaluate(params)?;
                let r = right.evaluate(params)?;
                Ok(l * r)
            }
            Self::Divide(left, right) => {
                let l = left.evaluate(params)?;
                let r = right.evaluate(params)?;
                if r.abs() < 1e-10 {
                    Err(ExpressionError::DivisionByZero)
                } else {
                    Ok(l / r)
                }
            }
            Self::Negate(expr) => {
                let v = expr.evaluate(params)?;
                Ok(-v)
            }
            Self::Power(base, exp) => {
                let b = base.evaluate(params)?;
                let e = exp.evaluate(params)?;
                Ok(b.powf(e))
            }
            Self::Sqrt(expr) => {
                let v = expr.evaluate(params)?;
                if v < 0.0 {
                    Err(ExpressionError::EvaluationError(
                        "Square root of negative number".into(),
                    ))
                } else {
                    Ok(v.sqrt())
                }
            }
            Self::Sin(expr) => {
                let v = expr.evaluate(params)?;
                Ok(v.sin())
            }
            Self::Cos(expr) => {
                let v = expr.evaluate(params)?;
                Ok(v.cos())
            }
            Self::Tan(expr) => {
                let v = expr.evaluate(params)?;
                Ok(v.tan())
            }
            Self::Abs(expr) => {
                let v = expr.evaluate(params)?;
                Ok(v.abs())
            }
        }
    }

    /// 获取依赖的参数 ID 列表
    pub fn dependencies(&self) -> Vec<ParameterId> {
        let mut deps = Vec::new();
        self.collect_dependencies(&mut deps);
        deps
    }

    fn collect_dependencies(&self, deps: &mut Vec<ParameterId>) {
        match self {
            Self::Constant(_) => {}
            Self::Parameter(id) => {
                if !deps.contains(id) {
                    deps.push(*id);
                }
            }
            Self::Add(l, r)
            | Self::Subtract(l, r)
            | Self::Multiply(l, r)
            | Self::Divide(l, r)
            | Self::Power(l, r) => {
                l.collect_dependencies(deps);
                r.collect_dependencies(deps);
            }
            Self::Negate(e)
            | Self::Sqrt(e)
            | Self::Sin(e)
            | Self::Cos(e)
            | Self::Tan(e)
            | Self::Abs(e) => {
                e.collect_dependencies(deps);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constant_expression() {
        let expr = Expression::constant(42.0);
        let params = ParameterTable::new();
        assert_eq!(expr.evaluate(&params).unwrap(), 42.0);
    }

    #[test]
    fn test_parameter_expression() {
        let mut params = ParameterTable::new();
        let id = params.add_float("x".into(), 10.0);

        let expr = Expression::parameter(id);
        assert_eq!(expr.evaluate(&params).unwrap(), 10.0);
    }

    #[test]
    fn test_arithmetic_expressions() {
        let mut params = ParameterTable::new();
        let id1 = params.add_float("x".into(), 10.0);
        let id2 = params.add_float("y".into(), 5.0);

        // x + y
        let expr = Expression::add(Expression::parameter(id1), Expression::parameter(id2));
        assert_eq!(expr.evaluate(&params).unwrap(), 15.0);

        // x * y
        let expr = Expression::multiply(Expression::parameter(id1), Expression::parameter(id2));
        assert_eq!(expr.evaluate(&params).unwrap(), 50.0);

        // x / y
        let expr = Expression::divide(Expression::parameter(id1), Expression::parameter(id2));
        assert_eq!(expr.evaluate(&params).unwrap(), 2.0);
    }

    #[test]
    fn test_complex_expression() {
        let mut params = ParameterTable::new();
        let id1 = params.add_float("x".into(), 3.0);
        let id2 = params.add_float("y".into(), 4.0);

        // sqrt(x^2 + y^2)
        let expr = Expression::Sqrt(Box::new(Expression::add(
            Expression::Power(
                Box::new(Expression::parameter(id1)),
                Box::new(Expression::constant(2.0)),
            ),
            Expression::Power(
                Box::new(Expression::parameter(id2)),
                Box::new(Expression::constant(2.0)),
            ),
        )));

        assert!((expr.evaluate(&params).unwrap() - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_division_by_zero() {
        let params = ParameterTable::new();
        let expr = Expression::divide(Expression::constant(10.0), Expression::constant(0.0));
        assert!(matches!(
            expr.evaluate(&params),
            Err(ExpressionError::DivisionByZero)
        ));
    }

    #[test]
    fn test_expression_dependencies() {
        let mut params = ParameterTable::new();
        let id1 = params.add_float("x".into(), 10.0);
        let id2 = params.add_float("y".into(), 5.0);

        let expr = Expression::add(
            Expression::parameter(id1),
            Expression::multiply(Expression::parameter(id2), Expression::constant(2.0)),
        );

        let deps = expr.dependencies();
        assert_eq!(deps.len(), 2);
        assert!(deps.contains(&id1));
        assert!(deps.contains(&id2));
    }
}
