//! 编译期穷尽原Constraint的残差分派；新增类型必须显式补齐。
use super::*;
pub(super) fn one<S: DifferentiableScalar>(
    constraint: &Constraint,
    view: &EntityState<'_, S>,
) -> Result<Vec<S>, ConstraintError> {
    match constraint {
        Constraint::Distance { .. }
        | Constraint::DistanceX { .. }
        | Constraint::DistanceY { .. }
        | Constraint::DistanceZ { .. }
        | Constraint::PointLineDistancePoints { .. }
        | Constraint::ParallelDistancePoints { .. }
        | Constraint::DistanceRelationPoints { .. }
        | Constraint::EqualDistance { .. } => distance_constraints::one(constraint, view),
        Constraint::Angle { .. }
        | Constraint::Parallel { .. }
        | Constraint::Perpendicular { .. }
        | Constraint::Horizontal { .. }
        | Constraint::Vertical { .. }
        | Constraint::HorizontalPoints { .. }
        | Constraint::VerticalPoints { .. }
        | Constraint::EqualAnglePoints { .. }
        | Constraint::AnglePoints { .. }
        | Constraint::ParallelPoints { .. }
        | Constraint::PerpendicularPoints { .. }
        | Constraint::ArcSweepAnglePoints { .. } => orientation_constraints::one(constraint, view),
        Constraint::Coincident { .. }
        | Constraint::Collinear { .. }
        | Constraint::Symmetric { .. }
        | Constraint::PointOnLine { .. }
        | Constraint::PointOnCircle { .. }
        | Constraint::Midpoint { .. }
        | Constraint::Concentric { .. }
        | Constraint::PointOnLinePoints { .. }
        | Constraint::PointOnRayPoints { .. }
        | Constraint::PointOnCirclePoints { .. }
        | Constraint::MidpointPoints { .. }
        | Constraint::SymmetricPoints { .. }
        | Constraint::PlanarSymmetricPoints { .. } => incidence_constraints::one(constraint, view),
        Constraint::EqualLength { .. }
        | Constraint::EqualRadius { .. }
        | Constraint::Radius { .. }
        | Constraint::Diameter { .. }
        | Constraint::ArcLength { .. }
        | Constraint::LockCoordinate { .. }
        | Constraint::Fixed { .. }
        | Constraint::ArcSagittaPoints { .. }
        | Constraint::ArcLengthPoints { .. } => size_constraints::one(constraint, view),
        Constraint::Tangent { .. }
        | Constraint::CircleTangent { .. }
        | Constraint::TangentLineCirclePoints { .. }
        | Constraint::TangentCirclesPoints { .. } => tangent_constraints::one(constraint, view),
        Constraint::CurveCoincident { .. }
        | Constraint::CurveContinuity { .. }
        | Constraint::CurveControlPoint { .. }
        | Constraint::CurveWeight { .. }
        | Constraint::NormalAxis { .. }
        | Constraint::CurveDirection { .. }
        | Constraint::CurveLengthRelation { .. }
        | Constraint::CurveLength { .. }
        | Constraint::CurveTangent { .. }
        | Constraint::PointCurveDistance { .. }
        | Constraint::PointOnCurve { .. } => curve_constraints::one(constraint, view),
    }
}
