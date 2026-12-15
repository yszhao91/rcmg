//! 约束引用、诊断名称与方程规模元数据。

extern crate alloc;

use alloc::vec::Vec;
use super::{Constraint, ContinuityOrder, EntityId};

impl Constraint {
    /// 返回约束引用的全部实体。
    pub fn entity_ids(&self) -> Vec<EntityId> {
        match self {
            Self::Distance { entity_a, entity_b, .. } | Self::DistanceX { entity_a, entity_b, .. }
            | Self::DistanceY { entity_a, entity_b, .. } | Self::DistanceZ { entity_a, entity_b, .. } => alloc::vec![*entity_a, *entity_b],
            Self::PointLineDistancePoints { point, start, end, .. } => alloc::vec![*point, *start, *end],
            Self::ParallelDistancePoints { a0, a1, b0, b1, .. } => alloc::vec![*a0, *a1, *b0, *b1],
            Self::Angle { line_a, line_b, .. } | Self::Parallel { line_a, line_b }
            | Self::Perpendicular { line_a, line_b } | Self::EqualLength { line_a, line_b } => alloc::vec![*line_a, *line_b],
            Self::Coincident { point_a, point_b } | Self::HorizontalPoints { point_a, point_b }
            | Self::VerticalPoints { point_a, point_b } => alloc::vec![*point_a, *point_b],
            Self::Tangent { curve_a, curve_b, point } => { let mut ids = alloc::vec![*curve_a, *curve_b]; if let Some(point) = point { ids.push(*point); } ids }
            Self::CircleTangent { circle_a, circle_b, .. } | Self::EqualRadius { circle_a, circle_b }
            | Self::Concentric { circle_a, circle_b } => alloc::vec![*circle_a, *circle_b],
            Self::Horizontal { line } | Self::Vertical { line } => alloc::vec![*line],
            Self::Collinear { point_a, point_b, point_c } => alloc::vec![*point_a, *point_b, *point_c],
            Self::Symmetric { entity_a, entity_b, axis } => alloc::vec![*entity_a, *entity_b, *axis],
            Self::DistanceRelationPoints { entity_a, entity_b, entity_c, entity_d, .. }
            | Self::EqualDistance { entity_a, entity_b, entity_c, entity_d } => alloc::vec![*entity_a, *entity_b, *entity_c, *entity_d],
            Self::Radius { circle, .. } | Self::Diameter { circle, .. } => alloc::vec![*circle],
            Self::ArcLength { arc, .. } => alloc::vec![*arc],
            Self::LockCoordinate { entity, .. } | Self::Fixed { entity } => alloc::vec![*entity],
            Self::PointOnLine { point, line } | Self::Midpoint { point, line } => alloc::vec![*point, *line],
            Self::PointOnCircle { point, circle } => alloc::vec![*point, *circle],
            Self::AnglePoints { a0, a1, b0, b1, .. } | Self::ParallelPoints { a0, a1, b0, b1 }
            | Self::PerpendicularPoints { a0, a1, b0, b1 } => alloc::vec![*a0, *a1, *b0, *b1],
            Self::PointOnLinePoints { point, start, end } | Self::MidpointPoints { point, start, end } => alloc::vec![*point, *start, *end],
            Self::PointOnRayPoints { point, origin, through } => alloc::vec![*point, *origin, *through],
            Self::PointOnCirclePoints { point, center, rim } => alloc::vec![*point, *center, *rim],
            Self::SymmetricPoints { a, b, axis_start, axis_end }
            | Self::PlanarSymmetricPoints { a, b, axis_start, axis_end, .. } => alloc::vec![*a, *b, *axis_start, *axis_end],
            Self::TangentLineCirclePoints { line_start, line_end, center, rim, .. } => alloc::vec![*line_start, *line_end, *center, *rim],
            Self::TangentCirclesPoints { center_a, rim_a, center_b, rim_b, .. } => alloc::vec![*center_a, *rim_a, *center_b, *rim_b],
            Self::ArcSagittaPoints { center, start, end, .. }
            | Self::ArcLengthPoints { center, start, end, .. }
            | Self::ArcSweepAnglePoints { center, start, end, .. } => {
                alloc::vec![*center, *start, *end]
            }
            Self::PointOnCurve { point, curve, parameter } => alloc::vec![*point, *curve, *parameter],
            Self::PointCurveDistance { point, curve, parameter, .. } => alloc::vec![*point, *curve, *parameter],
            Self::CurveCoincident { curve_a, parameter_a, curve_b, parameter_b }
            | Self::CurveTangent { curve_a, parameter_a, curve_b, parameter_b, .. }
            | Self::CurveContinuity { curve_a, parameter_a, curve_b, parameter_b, .. } => alloc::vec![*curve_a, *parameter_a, *curve_b, *parameter_b],
            Self::EqualAnglePoints {a0,apex_a,a1,b0,apex_b,b1,..} => alloc::vec![*a0,*apex_a,*a1,*b0,*apex_b,*b1],
            Self::CurveWeight {curve, parameter, ..} => alloc::vec![*curve,*parameter],
            Self::NormalAxis {entity, axis} => alloc::vec![*entity,*axis],
            Self::CurveDirection {curve, parameter, axis, ..} => alloc::vec![*curve,*parameter,*axis],
            Self::CurveLengthRelation {curve_a,curve_b,..} => alloc::vec![*curve_a,*curve_b],
            Self::CurveLength { curve, .. } => alloc::vec![*curve],
            Self::CurveControlPoint { curve, point, .. } => alloc::vec![*curve, *point],
        }
    }

    /// 返回稳定的约束类型名。
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Distance { .. } => "Distance", Self::DistanceX { .. } => "DistanceX", Self::DistanceY { .. } => "DistanceY", Self::DistanceZ { .. } => "DistanceZ",
            Self::PointLineDistancePoints { .. } => "PointLineDistancePoints",
            Self::ParallelDistancePoints { .. } => "ParallelDistancePoints",
            Self::Angle { .. } => "Angle", Self::Parallel { .. } => "Parallel", Self::Perpendicular { .. } => "Perpendicular", Self::Coincident { .. } => "Coincident",
            Self::Tangent { .. } => "Tangent", Self::CircleTangent { .. } => "CircleTangent", Self::Horizontal { .. } => "Horizontal", Self::Vertical { .. } => "Vertical",
            Self::HorizontalPoints { .. } => "HorizontalPoints", Self::VerticalPoints { .. } => "VerticalPoints", Self::Collinear { .. } => "Collinear", Self::Symmetric { .. } => "Symmetric",
            Self::EqualLength { .. } => "EqualLength", Self::EqualRadius { .. } => "EqualRadius", Self::EqualDistance { .. } => "EqualDistance", Self::Radius { .. } => "Radius",
            Self::Diameter { .. } => "Diameter", Self::ArcLength { .. } => "ArcLength", Self::LockCoordinate { .. } => "LockCoordinate", Self::Fixed { .. } => "Fixed",
            Self::PointOnLine { .. } => "PointOnLine", Self::PointOnCircle { .. } => "PointOnCircle", Self::Midpoint { .. } => "Midpoint", Self::Concentric { .. } => "Concentric",
            Self::EqualAnglePoints { .. } => "EqualAnglePoints",
            Self::CurveWeight { .. } => "CurveWeight",
            Self::NormalAxis { .. } => "NormalAxis",
            Self::CurveDirection { .. } => "CurveDirection",
            Self::CurveLengthRelation { .. } => "CurveLengthRelation",
            Self::AnglePoints { .. } => "AnglePoints", Self::ParallelPoints { .. } => "ParallelPoints", Self::PerpendicularPoints { .. } => "PerpendicularPoints",
            Self::PointOnLinePoints { .. } => "PointOnLinePoints", Self::PointOnRayPoints { .. } => "PointOnRayPoints", Self::PointOnCirclePoints { .. } => "PointOnCirclePoints", Self::MidpointPoints { .. } => "MidpointPoints",
            Self::SymmetricPoints { .. } => "SymmetricPoints", Self::PlanarSymmetricPoints { .. } => "PlanarSymmetricPoints",
            Self::TangentLineCirclePoints { .. } => "TangentLineCirclePoints",
            Self::TangentCirclesPoints { .. } => "TangentCirclesPoints", Self::ArcLengthPoints { .. } => "ArcLengthPoints",
            Self::ArcSweepAnglePoints { .. } => "ArcSweepAnglePoints",
            Self::ArcSagittaPoints { .. } => "ArcSagittaPoints",
            Self::DistanceRelationPoints { .. } => "DistanceRelationPoints",
            Self::PointOnCurve { .. } => "PointOnCurve", Self::CurveCoincident { .. } => "CurveCoincident", Self::CurveTangent { .. } => "CurveTangent",
            Self::PointCurveDistance { .. } => "PointCurveDistance",
            Self::CurveContinuity { .. } => "CurveContinuity", Self::CurveLength { .. } => "CurveLength",
            Self::CurveControlPoint { .. } => "CurveControlPoint",
        }
    }

    /// 返回约束的标称残差维数。
    pub fn equation_count(&self) -> usize {
        match self {
            Self::Fixed { .. } => 0,
            Self::Coincident { .. } | Self::Parallel { .. } | Self::Collinear { .. } | Self::Symmetric { .. }
            | Self::PointOnLine { .. } | Self::Midpoint { .. } | Self::Concentric { .. } | Self::ParallelPoints { .. }
            | Self::PointOnLinePoints { .. } | Self::MidpointPoints { .. } | Self::SymmetricPoints { .. }
            | Self::PointOnCurve { .. } | Self::CurveCoincident { .. } => 3,
            Self::PlanarSymmetricPoints { .. } => 2,
            Self::PointOnRayPoints { .. } => 4,
            Self::ParallelDistancePoints { .. } => 4,
            Self::NormalAxis { .. } | Self::CurveDirection { .. } | Self::CurveControlPoint { .. } => 3,
            Self::CurveWeight { .. } | Self::PointCurveDistance { .. } => 2,
            Self::Tangent { point: Some(_), .. } => 3,
            Self::CurveTangent { coincident, .. } => 3 + if *coincident { 3 } else { 0 },
            Self::CurveContinuity { order, .. } => 3 + match order {
                ContinuityOrder::G0 => 0,
                ContinuityOrder::G1 => 3,
                ContinuityOrder::G2 => 6,
            },
            _ => 1,
        }
    }
}
