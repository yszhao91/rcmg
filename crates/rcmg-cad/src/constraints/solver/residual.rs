//! 几何约束到数值残差族的穷举分派。

use alloc::vec::Vec;

use super::{curve_residual, dimensional_residual, relation_residual};
use super::model::ConstraintError;
use super::super::types::{Constraint, GeometricEntity};

pub(crate) fn all(
    constraints: &[Constraint], entities: &[GeometricEntity],
) -> Result<Vec<f64>, ConstraintError> {
    let mut result = Vec::new();
    for constraint in constraints { result.extend(one(constraint, entities)?); }
    Ok(result)
}

pub(crate) fn one(
    constraint: &Constraint, entities: &[GeometricEntity],
) -> Result<Vec<f64>, ConstraintError> {
    match constraint {
        Constraint::Distance { .. }
        | Constraint::DistanceX { .. }
        | Constraint::DistanceY { .. }
        | Constraint::DistanceZ { .. }
        | Constraint::PointLineDistancePoints { .. }
        | Constraint::ParallelDistancePoints { .. }
        | Constraint::Angle { .. }
        | Constraint::EqualAnglePoints { .. }
        | Constraint::AnglePoints { .. }
        | Constraint::EqualLength { .. }
        | Constraint::EqualRadius { .. }
        | Constraint::DistanceRelationPoints { .. }
        | Constraint::EqualDistance { .. }
        | Constraint::Radius { .. }
        | Constraint::Diameter { .. }
        | Constraint::ArcLength { .. }
        | Constraint::ArcSagittaPoints { .. }
        | Constraint::ArcLengthPoints { .. }
        | Constraint::ArcSweepAnglePoints { .. }
        | Constraint::LockCoordinate { .. } => dimensional_residual::one(constraint, entities),
        Constraint::PointOnCurve { .. }
        | Constraint::PointCurveDistance { .. }
        | Constraint::CurveCoincident { .. }
        | Constraint::CurveTangent { .. }
        | Constraint::CurveContinuity { .. }
        | Constraint::CurveWeight { .. }
        | Constraint::NormalAxis { .. }
        | Constraint::CurveDirection { .. }
        | Constraint::CurveLengthRelation { .. }
        | Constraint::CurveLength { .. }
        | Constraint::CurveControlPoint { .. } => curve_residual::one(constraint, entities),
        Constraint::Parallel { .. }
        | Constraint::Perpendicular { .. }
        | Constraint::Coincident { .. }
        | Constraint::Tangent { .. }
        | Constraint::CircleTangent { .. }
        | Constraint::Horizontal { .. }
        | Constraint::Vertical { .. }
        | Constraint::HorizontalPoints { .. }
        | Constraint::VerticalPoints { .. }
        | Constraint::Collinear { .. }
        | Constraint::Symmetric { .. }
        | Constraint::Fixed { .. }
        | Constraint::PointOnLine { .. }
        | Constraint::PointOnCircle { .. }
        | Constraint::Midpoint { .. }
        | Constraint::Concentric { .. }
        | Constraint::ParallelPoints { .. }
        | Constraint::PerpendicularPoints { .. }
        | Constraint::PointOnLinePoints { .. }
        | Constraint::PointOnRayPoints { .. }
        | Constraint::PointOnCirclePoints { .. }
        | Constraint::MidpointPoints { .. }
        | Constraint::SymmetricPoints { .. }
        | Constraint::PlanarSymmetricPoints { .. }
        | Constraint::TangentLineCirclePoints { .. }
        | Constraint::TangentCirclesPoints { .. } => relation_residual::one(constraint, entities),
    }
}
