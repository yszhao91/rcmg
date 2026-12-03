//! 参数表达式 AST 的唯一稳定 schema 编解码器。

use alloc::boxed::Box;
use alloc::string::ToString;

use crate::parametric::{Expression, ParameterId};

use super::schema::{ExpressionSchema, SerializationError};

/// 将运行时表达式递归转换为稳定 schema。
pub fn expression_to_schema(expression: &Expression) -> ExpressionSchema {
    match expression {
        Expression::Constant(value) => ExpressionSchema::Constant64 { value: *value },
        Expression::Parameter(id) => ExpressionSchema::Parameter { id: id.0.to_string() },
        Expression::Add(left, right) => ExpressionSchema::Add {
            left: Box::new(expression_to_schema(left)), right: Box::new(expression_to_schema(right)),
        },
        Expression::Subtract(left, right) => ExpressionSchema::Subtract {
            left: Box::new(expression_to_schema(left)), right: Box::new(expression_to_schema(right)),
        },
        Expression::Multiply(left, right) => ExpressionSchema::Multiply {
            left: Box::new(expression_to_schema(left)), right: Box::new(expression_to_schema(right)),
        },
        Expression::Divide(left, right) => ExpressionSchema::Divide {
            left: Box::new(expression_to_schema(left)), right: Box::new(expression_to_schema(right)),
        },
        Expression::Power(base, exponent) => ExpressionSchema::Power {
            base: Box::new(expression_to_schema(base)), exponent: Box::new(expression_to_schema(exponent)),
        },
        Expression::Negate(value) => unary(value, |expr| ExpressionSchema::Negate { expr }),
        Expression::Sqrt(value) => unary(value, |expr| ExpressionSchema::Sqrt { expr }),
        Expression::Sin(value) => unary(value, |expr| ExpressionSchema::Sin { expr }),
        Expression::Cos(value) => unary(value, |expr| ExpressionSchema::Cos { expr }),
        Expression::Tan(value) => unary(value, |expr| ExpressionSchema::Tan { expr }),
        Expression::Abs(value) => unary(value, |expr| ExpressionSchema::Abs { expr }),
    }
}

/// 从稳定 schema 递归恢复运行时表达式。
pub fn expression_from_schema(schema: &ExpressionSchema) -> Result<Expression, SerializationError> {
    match schema {
        ExpressionSchema::Constant { value } => Ok(Expression::Constant(f64::from(*value))),
        ExpressionSchema::Constant64 { value } => Ok(Expression::Constant(*value)),
        ExpressionSchema::Parameter { id } => Ok(Expression::Parameter(ParameterId(parse_id(id)?))),
        ExpressionSchema::Add { left, right } => binary(left, right, Expression::Add),
        ExpressionSchema::Subtract { left, right } => binary(left, right, Expression::Subtract),
        ExpressionSchema::Multiply { left, right } => binary(left, right, Expression::Multiply),
        ExpressionSchema::Divide { left, right } => binary(left, right, Expression::Divide),
        ExpressionSchema::Power { base, exponent } => binary(base, exponent, Expression::Power),
        ExpressionSchema::Negate { expr } => decode_unary(expr, Expression::Negate),
        ExpressionSchema::Sqrt { expr } => decode_unary(expr, Expression::Sqrt),
        ExpressionSchema::Sin { expr } => decode_unary(expr, Expression::Sin),
        ExpressionSchema::Cos { expr } => decode_unary(expr, Expression::Cos),
        ExpressionSchema::Tan { expr } => decode_unary(expr, Expression::Tan),
        ExpressionSchema::Abs { expr } => decode_unary(expr, Expression::Abs),
    }
}

fn unary(value: &Expression, constructor: impl FnOnce(Box<ExpressionSchema>) -> ExpressionSchema)
    -> ExpressionSchema {
    constructor(Box::new(expression_to_schema(value)))
}

fn binary(left: &ExpressionSchema, right: &ExpressionSchema,
    constructor: impl FnOnce(Box<Expression>, Box<Expression>) -> Expression)
    -> Result<Expression, SerializationError> {
    Ok(constructor(Box::new(expression_from_schema(left)?), Box::new(expression_from_schema(right)?)))
}

fn decode_unary(value: &ExpressionSchema,
    constructor: impl FnOnce(Box<Expression>) -> Expression) -> Result<Expression, SerializationError> {
    Ok(constructor(Box::new(expression_from_schema(value)?)))
}

fn parse_id(value: &str) -> Result<u64, SerializationError> {
    value.parse().map_err(|_| SerializationError::FormatError(
        alloc::format!("Invalid expression parameter ID: {value}"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_expression_keeps_f64_constants_and_dependencies() {
        let expression = Expression::Sqrt(Box::new(Expression::Add(
            Box::new(Expression::Power(
                Box::new(Expression::Parameter(ParameterId(7))),
                Box::new(Expression::Constant(2.0)),
            )),
            Box::new(Expression::Constant(0.123_456_789_123)),
        )));
        let restored = expression_from_schema(&expression_to_schema(&expression)).unwrap();
        assert_eq!(restored.dependencies(), vec![ParameterId(7)]);
        match restored {
            Expression::Sqrt(_) => {}
            _ => panic!("表达式根节点类型丢失"),
        }
    }
}
