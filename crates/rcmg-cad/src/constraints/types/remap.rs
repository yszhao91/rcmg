//! 约束区域切分后的实体 ID 重映射。

use super::{Constraint, EntityId};

pub(crate) fn remap_constraint(value: &Constraint, map: &[Option<EntityId>]) -> Option<Constraint> {
    let id = |value: EntityId| map.get(value.0).copied().flatten();
    Some(match value {
        Constraint::Distance { entity_a, entity_b, distance } => Constraint::Distance { entity_a: id(*entity_a)?, entity_b: id(*entity_b)?, distance: *distance },
        Constraint::DistanceX { entity_a, entity_b, distance } => Constraint::DistanceX { entity_a: id(*entity_a)?, entity_b: id(*entity_b)?, distance: *distance },
        Constraint::DistanceY { entity_a, entity_b, distance } => Constraint::DistanceY { entity_a: id(*entity_a)?, entity_b: id(*entity_b)?, distance: *distance },
        Constraint::PointLineDistancePoints { point, start, end, distance, side, plane_normal } => Constraint::PointLineDistancePoints { point: id(*point)?, start: id(*start)?, end: id(*end)?, distance: *distance, side: *side, plane_normal: *plane_normal },
        Constraint::ParallelDistancePoints { a0, a1, b0, b1, distance, side, plane_normal } => Constraint::ParallelDistancePoints { a0: id(*a0)?, a1: id(*a1)?, b0: id(*b0)?, b1: id(*b1)?, distance: *distance, side: *side, plane_normal: *plane_normal },
        Constraint::DistanceZ { entity_a, entity_b, distance } => Constraint::DistanceZ { entity_a: id(*entity_a)?, entity_b: id(*entity_b)?, distance: *distance },
        Constraint::Angle { line_a, line_b, angle, branch, plane_normal } => Constraint::Angle { line_a: id(*line_a)?, line_b: id(*line_b)?, angle: *angle, branch: *branch, plane_normal: *plane_normal },
        Constraint::Parallel { line_a, line_b } => Constraint::Parallel { line_a: id(*line_a)?, line_b: id(*line_b)? },
        Constraint::Perpendicular { line_a, line_b } => Constraint::Perpendicular { line_a: id(*line_a)?, line_b: id(*line_b)? },
        Constraint::Coincident { point_a, point_b } => Constraint::Coincident { point_a: id(*point_a)?, point_b: id(*point_b)? },
        Constraint::Tangent { curve_a, curve_b, point } => Constraint::Tangent { curve_a: id(*curve_a)?, curve_b: id(*curve_b)?, point: match point { Some(value) => Some(id(*value)?), None => None } },
        Constraint::CircleTangent { circle_a, circle_b, mode } => Constraint::CircleTangent { circle_a: id(*circle_a)?, circle_b: id(*circle_b)?, mode: *mode },
        Constraint::Horizontal { line } => Constraint::Horizontal { line: id(*line)? }, Constraint::Vertical { line } => Constraint::Vertical { line: id(*line)? },
        Constraint::HorizontalPoints { point_a, point_b } => Constraint::HorizontalPoints { point_a: id(*point_a)?, point_b: id(*point_b)? },
        Constraint::VerticalPoints { point_a, point_b } => Constraint::VerticalPoints { point_a: id(*point_a)?, point_b: id(*point_b)? },
        Constraint::Collinear { point_a, point_b, point_c } => Constraint::Collinear { point_a: id(*point_a)?, point_b: id(*point_b)?, point_c: id(*point_c)? },
        Constraint::Symmetric { entity_a, entity_b, axis } => Constraint::Symmetric { entity_a: id(*entity_a)?, entity_b: id(*entity_b)?, axis: id(*axis)? },
        Constraint::EqualLength { line_a, line_b } => Constraint::EqualLength { line_a: id(*line_a)?, line_b: id(*line_b)? },
        Constraint::EqualRadius { circle_a, circle_b } => Constraint::EqualRadius { circle_a: id(*circle_a)?, circle_b: id(*circle_b)? },
        Constraint::EqualDistance { entity_a, entity_b, entity_c, entity_d } => Constraint::EqualDistance { entity_a: id(*entity_a)?, entity_b: id(*entity_b)?, entity_c: id(*entity_c)?, entity_d: id(*entity_d)? },
        Constraint::Radius { circle, radius } => Constraint::Radius { circle: id(*circle)?, radius: *radius }, Constraint::Diameter { circle, diameter } => Constraint::Diameter { circle: id(*circle)?, diameter: *diameter },
        Constraint::ArcLength { arc, length } => Constraint::ArcLength { arc: id(*arc)?, length: *length }, Constraint::LockCoordinate { entity, axis, value } => Constraint::LockCoordinate { entity: id(*entity)?, axis: *axis, value: *value },
        Constraint::Fixed { entity } => Constraint::Fixed { entity: id(*entity)? }, Constraint::PointOnLine { point, line } => Constraint::PointOnLine { point: id(*point)?, line: id(*line)? },
        Constraint::PointOnCircle { point, circle } => Constraint::PointOnCircle { point: id(*point)?, circle: id(*circle)? }, Constraint::Midpoint { point, line } => Constraint::Midpoint { point: id(*point)?, line: id(*line)? },
        Constraint::Concentric { circle_a, circle_b } => Constraint::Concentric { circle_a: id(*circle_a)?, circle_b: id(*circle_b)? },
        Constraint::AnglePoints { a0, a1, b0, b1, angle, branch, plane_normal } => Constraint::AnglePoints { a0: id(*a0)?, a1: id(*a1)?, b0: id(*b0)?, b1: id(*b1)?, angle: *angle, branch: *branch, plane_normal: *plane_normal },
        Constraint::ParallelPoints { a0, a1, b0, b1 } => Constraint::ParallelPoints { a0: id(*a0)?, a1: id(*a1)?, b0: id(*b0)?, b1: id(*b1)? },
        Constraint::PerpendicularPoints { a0, a1, b0, b1 } => Constraint::PerpendicularPoints { a0: id(*a0)?, a1: id(*a1)?, b0: id(*b0)?, b1: id(*b1)? },
        Constraint::PointOnLinePoints { point, start, end } => Constraint::PointOnLinePoints { point: id(*point)?, start: id(*start)?, end: id(*end)? },
        Constraint::PointOnRayPoints { point, origin, through } => Constraint::PointOnRayPoints { point: id(*point)?, origin: id(*origin)?, through: id(*through)? },
        Constraint::PointOnCirclePoints { point, center, rim } => Constraint::PointOnCirclePoints { point: id(*point)?, center: id(*center)?, rim: id(*rim)? },
        Constraint::MidpointPoints { point, start, end } => Constraint::MidpointPoints { point: id(*point)?, start: id(*start)?, end: id(*end)? },
        Constraint::SymmetricPoints { a, b, axis_start, axis_end } => Constraint::SymmetricPoints { a: id(*a)?, b: id(*b)?, axis_start: id(*axis_start)?, axis_end: id(*axis_end)? },
        Constraint::PlanarSymmetricPoints { a, b, axis_start, axis_end, plane_normal } => Constraint::PlanarSymmetricPoints { a: id(*a)?, b: id(*b)?, axis_start: id(*axis_start)?, axis_end: id(*axis_end)?, plane_normal: *plane_normal },
        Constraint::TangentLineCirclePoints { line_start, line_end, center, rim, plane_normal, side } => Constraint::TangentLineCirclePoints { line_start: id(*line_start)?, line_end: id(*line_end)?, center: id(*center)?, rim: id(*rim)?, plane_normal: *plane_normal, side: *side },
        Constraint::TangentCirclesPoints { center_a, rim_a, center_b, rim_b, mode } => Constraint::TangentCirclesPoints { center_a: id(*center_a)?, rim_a: id(*rim_a)?, center_b: id(*center_b)?, rim_b: id(*rim_b)?, mode: *mode },
        Constraint::ArcLengthPoints { center, start, end, length, branch, plane_normal } => Constraint::ArcLengthPoints { center: id(*center)?, start: id(*start)?, end: id(*end)?, length: *length, branch: *branch, plane_normal: *plane_normal },
        Constraint::ArcSagittaPoints { center, start, end, sagitta_m, branch, plane_normal } => Constraint::ArcSagittaPoints { center: id(*center)?, start: id(*start)?, end: id(*end)?, sagitta_m: *sagitta_m, branch: *branch, plane_normal: *plane_normal },
        Constraint::DistanceRelationPoints { entity_a, entity_b, entity_c, entity_d, ratio, offset_m } => Constraint::DistanceRelationPoints { entity_a: id(*entity_a)?, entity_b: id(*entity_b)?, entity_c: id(*entity_c)?, entity_d: id(*entity_d)?, ratio: *ratio, offset_m: *offset_m },
        Constraint::ArcSweepAnglePoints { center, start, end, angle, branch, plane_normal } => Constraint::ArcSweepAnglePoints { center: id(*center)?, start: id(*start)?, end: id(*end)?, angle: *angle, branch: *branch, plane_normal: *plane_normal },
        Constraint::PointOnCurve { point, curve, parameter } => Constraint::PointOnCurve { point: id(*point)?, curve: id(*curve)?, parameter: id(*parameter)? },
        Constraint::PointCurveDistance { point, curve, parameter, distance } => Constraint::PointCurveDistance { point: id(*point)?, curve: id(*curve)?, parameter: id(*parameter)?, distance: *distance },
        Constraint::CurveCoincident { curve_a, parameter_a, curve_b, parameter_b } => Constraint::CurveCoincident { curve_a: id(*curve_a)?, parameter_a: id(*parameter_a)?, curve_b: id(*curve_b)?, parameter_b: id(*parameter_b)? },
        Constraint::CurveTangent { curve_a, parameter_a, curve_b, parameter_b, alignment, coincident } => Constraint::CurveTangent { curve_a: id(*curve_a)?, parameter_a: id(*parameter_a)?, curve_b: id(*curve_b)?, parameter_b: id(*parameter_b)?, alignment: *alignment, coincident: *coincident },
        Constraint::CurveContinuity { curve_a, parameter_a, curve_b, parameter_b, order, alignment } => Constraint::CurveContinuity { curve_a: id(*curve_a)?, parameter_a: id(*parameter_a)?, curve_b: id(*curve_b)?, parameter_b: id(*parameter_b)?, order: *order, alignment: *alignment },
        Constraint::EqualAnglePoints {a0,apex_a,a1,b0,apex_b,b1,branch_a,branch_b,plane_normal} =>
            Constraint::EqualAnglePoints { a0: id(*a0)?, apex_a: id(*apex_a)?, a1: id(*a1)?, b0: id(*b0)?, apex_b: id(*apex_b)?, b1: id(*b1)?, branch_a:*branch_a, branch_b:*branch_b, plane_normal:*plane_normal },
        Constraint::CurveWeight {curve,index,parameter} =>
            Constraint::CurveWeight {curve:id(*curve)?,index:*index,parameter:id(*parameter)?},
        Constraint::NormalAxis {entity,axis} => Constraint::NormalAxis {entity:id(*entity)?,axis:id(*axis)?},
        Constraint::CurveDirection {curve,parameter,axis,alignment} =>
            Constraint::CurveDirection {curve:id(*curve)?,parameter:id(*parameter)?,axis:id(*axis)?,alignment:*alignment},
        Constraint::CurveLengthRelation {curve_a,curve_b,ratio,offset_m} =>
            Constraint::CurveLengthRelation {curve_a:id(*curve_a)?,curve_b:id(*curve_b)?,ratio:*ratio,offset_m:*offset_m},
        Constraint::CurveLength { curve, length } => Constraint::CurveLength { curve: id(*curve)?, length: *length },
        Constraint::CurveControlPoint { curve, control, point } => Constraint::CurveControlPoint { curve: id(*curve)?, control: *control, point: id(*point)? },
    })
}
