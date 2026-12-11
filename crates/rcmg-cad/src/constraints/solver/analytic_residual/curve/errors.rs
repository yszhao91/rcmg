//! 保留Owner失败和原始宿主源错误，不把取消/越界转换成几何未命中。
use super::{ConstraintError, NurbsProjectionError};
use rcmg_calculus::integrate::IntegrationError;

pub(super) fn projection(error: NurbsProjectionError<ConstraintError>) -> ConstraintError {
    let error = match error {
        NurbsProjectionError::Source { error, .. } => return error,
        NurbsProjectionError::NonFiniteParameter => NurbsProjectionError::NonFiniteParameter,
        NurbsProjectionError::WorkBudget => NurbsProjectionError::WorkBudget,
        NurbsProjectionError::NonFiniteControl(i) => NurbsProjectionError::NonFiniteControl(i),
        NurbsProjectionError::ArithmeticRange => NurbsProjectionError::ArithmeticRange,
    };
    ConstraintError::CurveProjection(error)
}

pub(super) fn integration(error: IntegrationError<ConstraintError>) -> ConstraintError {
    let error = match error {
        IntegrationError::Function(error) => return error,
        IntegrationError::InvalidInput => IntegrationError::InvalidInput,
        IntegrationError::EvaluationBudget => IntegrationError::EvaluationBudget,
        IntegrationError::NonFiniteValue => IntegrationError::NonFiniteValue,
        IntegrationError::ArithmeticRange => IntegrationError::ArithmeticRange,
        IntegrationError::RoundoffLimit => IntegrationError::RoundoffLimit,
        IntegrationError::DepthLimit => IntegrationError::DepthLimit,
    };
    ConstraintError::CurveIntegration(error)
}
