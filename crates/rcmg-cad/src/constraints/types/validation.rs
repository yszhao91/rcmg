//! 约束写入前的实体类型与目标数值验证。

use rcmg_core::{FloatScalar, XYZ};

use super::{Constraint, EntityId, GeometricEntity};

impl Constraint {
    /// 返回首个合同错误；调用方可在事务提交前拒绝非法约束。
    pub(crate) fn validation_error(&self, entities: &[GeometricEntity]) -> Option<&'static str> {
        let entity = |id: EntityId| entities.get(id.0);
        let point = |id| entity(id).is_some_and(is_point_like);
        let exact_point = |id| matches!(entity(id), Some(GeometricEntity::Point(_)));
        let line = |id| matches!(entity(id), Some(GeometricEntity::Line { .. }));
        let circle = |id| {
            matches!(
                entity(id),
                Some(GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. })
            )
        };
        let arc = |id| matches!(entity(id), Some(GeometricEntity::Arc { .. }));
        let curve = |id| matches!(entity(id), Some(GeometricEntity::Curve(_)));
        // 子域可固定某个解分支。周期回绕只对完整的周期曲线域成立。
        let parameter = |id, at| {
            let (Some(GeometricEntity::Curve(c)), Some(GeometricEntity::Parameter(p))) =
                (entity(id), entity(at))
            else {
                return false;
            };
            let Some(native) = super::CurveParameter::for_curve(c, p.value) else {
                return false;
            };
            p.minimum >= native.minimum
                && p.maximum <= native.maximum
                && p.minimum < p.maximum
                && (!p.periodic
                    || (native.periodic
                        && p.minimum == native.minimum
                        && p.maximum == native.maximum))
        };
        let valid = match self {
            Self::Distance {
                entity_a,
                entity_b,
                distance,
            }
            | Self::DistanceX {
                entity_a,
                entity_b,
                distance,
            }
            | Self::DistanceY {
                entity_a,
                entity_b,
                distance,
            }
            | Self::DistanceZ {
                entity_a,
                entity_b,
                distance,
            } => point(*entity_a) && point(*entity_b) && finite(*distance),
            Self::PointLineDistancePoints {
                point,
                start,
                end,
                distance,
                plane_normal,
                ..
            } => {
                all_points([*point, *start, *end], &exact_point)
                    && finite(*distance)
                    && *distance >= 0.0
                    && valid_normal(*plane_normal)
            }
            Self::ParallelDistancePoints {
                a0,
                a1,
                b0,
                b1,
                distance,
                plane_normal,
                ..
            } => {
                all_points([*a0, *a1, *b0, *b1], &exact_point)
                    && finite(*distance)
                    && *distance >= 0.0
                    && valid_normal(*plane_normal)
            }
            Self::Angle {
                line_a,
                line_b,
                angle,
                branch,
                plane_normal,
            } => line(*line_a) && line(*line_b) && valid_angle(*angle, *branch, *plane_normal),
            Self::Parallel { line_a, line_b }
            | Self::Perpendicular { line_a, line_b }
            | Self::EqualLength { line_a, line_b } => line(*line_a) && line(*line_b),
            Self::Coincident { point_a, point_b }
            | Self::HorizontalPoints { point_a, point_b }
            | Self::VerticalPoints { point_a, point_b } => point(*point_a) && point(*point_b),
            Self::Tangent {
                curve_a,
                curve_b,
                point: at,
            } => {
                let supported = (line(*curve_a) && circle(*curve_b))
                    || (circle(*curve_a) && line(*curve_b))
                    || (circle(*curve_a) && circle(*curve_b));
                supported && at.as_ref().is_none_or(|value| point(*value))
            }
            Self::CircleTangent {
                circle_a, circle_b, ..
            }
            | Self::EqualRadius { circle_a, circle_b }
            | Self::Concentric { circle_a, circle_b } => circle(*circle_a) && circle(*circle_b),
            Self::Horizontal { line: value } | Self::Vertical { line: value } => line(*value),
            Self::Collinear {
                point_a,
                point_b,
                point_c,
            } => point(*point_a) && point(*point_b) && point(*point_c),
            Self::Symmetric {
                entity_a,
                entity_b,
                axis,
            } => point(*entity_a) && point(*entity_b) && line(*axis),
            Self::EqualDistance {
                entity_a,
                entity_b,
                entity_c,
                entity_d,
            } => point(*entity_a) && point(*entity_b) && point(*entity_c) && point(*entity_d),
            Self::Radius {
                circle: value,
                radius,
            } => circle(*value) && positive(*radius),
            Self::Diameter {
                circle: value,
                diameter,
            } => circle(*value) && positive(*diameter),
            Self::ArcLength { arc: value, length } => arc(*value) && positive(*length),
            Self::LockCoordinate {
                entity: value,
                value: target,
                ..
            } => point(*value) && finite(*target),
            Self::Fixed { entity: value } => entity(*value).is_some(),
            Self::PointOnLine {
                point: value,
                line: target,
            }
            | Self::Midpoint {
                point: value,
                line: target,
            } => point(*value) && line(*target),
            Self::PointOnCircle {
                point: value,
                circle: target,
            } => point(*value) && circle(*target),
            Self::AnglePoints {
                a0,
                a1,
                b0,
                b1,
                angle,
                branch,
                plane_normal,
            } => {
                all_points([*a0, *a1, *b0, *b1], &exact_point)
                    && valid_angle(*angle, *branch, *plane_normal)
            }
            Self::ParallelPoints { a0, a1, b0, b1 }
            | Self::PerpendicularPoints { a0, a1, b0, b1 } => {
                all_points([*a0, *a1, *b0, *b1], &exact_point)
            }
            Self::PointOnLinePoints {
                point: value,
                start,
                end,
            }
            | Self::MidpointPoints {
                point: value,
                start,
                end,
            } => all_points([*value, *start, *end], &exact_point),
            Self::PointOnRayPoints {
                point: value,
                origin,
                through,
            } => all_points([*value, *origin, *through], &exact_point),
            Self::PointOnCirclePoints {
                point: value,
                center,
                rim,
            } => all_points([*value, *center, *rim], &exact_point),
            Self::SymmetricPoints {
                a,
                b,
                axis_start,
                axis_end,
            } => all_points([*a, *b, *axis_start, *axis_end], &exact_point),
            Self::PlanarSymmetricPoints {
                a,
                b,
                axis_start,
                axis_end,
                plane_normal,
            } => {
                all_points([*a, *b, *axis_start, *axis_end], &exact_point)
                    && valid_normal(*plane_normal)
            }
            Self::TangentLineCirclePoints {
                line_start,
                line_end,
                center,
                rim,
                plane_normal,
                side,
            } => {
                all_points([*line_start, *line_end, *center, *rim], &exact_point)
                    && finite(plane_normal.x)
                    && finite(plane_normal.y)
                    && finite(plane_normal.z)
                    && plane_normal.length() > 1.0e-8
                    && finite(*side)
                    && side.abs() > 0.5
            }
            Self::TangentCirclesPoints {
                center_a,
                rim_a,
                center_b,
                rim_b,
                ..
            } => all_points([*center_a, *rim_a, *center_b, *rim_b], &exact_point),
            Self::DistanceRelationPoints {
                entity_a,
                entity_b,
                entity_c,
                entity_d,
                ratio,
                offset_m,
            } => {
                all_points([*entity_a, *entity_b, *entity_c, *entity_d], &exact_point)
                    && positive(*ratio)
                    && finite(*offset_m)
            }
            Self::ArcSagittaPoints {
                center,
                start,
                end,
                sagitta_m,
                branch,
                plane_normal,
            } => {
                all_points([*center, *start, *end], &exact_point)
                    && center != start
                    && start != end
                    && center != end
                    && positive(*sagitta_m)
                    && valid_angle_branch(*branch, *plane_normal)
            }
            Self::ArcLengthPoints {
                center,
                start,
                end,
                length,
                branch,
                plane_normal,
            } => {
                all_points([*center, *start, *end], &exact_point)
                    && positive(*length)
                    && valid_angle_branch(*branch, *plane_normal)
            }
            Self::ArcSweepAnglePoints {
                center,
                start,
                end,
                angle,
                branch,
                plane_normal,
            } => {
                all_points([*center, *start, *end], &exact_point)
                    && valid_angle(*angle, *branch, *plane_normal)
            }
            Self::PointOnCurve {
                point: value,
                curve: target,
                parameter: at,
            } => exact_point(*value) && parameter(*target, *at),
            Self::PointCurveDistance {
                point: value,
                curve: target,
                parameter: at,
                distance,
            } => {
                exact_point(*value)
                    && parameter(*target, *at)
                    && finite(*distance)
                    && *distance >= 0.0
            }
            Self::CurveCoincident {
                curve_a,
                parameter_a,
                curve_b,
                parameter_b,
            }
            | Self::CurveTangent {
                curve_a,
                parameter_a,
                curve_b,
                parameter_b,
                ..
            }
            | Self::CurveContinuity {
                curve_a,
                parameter_a,
                curve_b,
                parameter_b,
                ..
            } => parameter(*curve_a, *parameter_a) && parameter(*curve_b, *parameter_b),
            Self::CurveWeight {curve, index, parameter} => {
                let Some(GeometricEntity::Curve(source))=entity(*curve) else {return Some("权重需要参数曲线")};
                // 维持有理二次的 CAD 准入下限，B 样条全部权重须严格为正。
                let floor=if matches!(source,rcmg_curve::ParametricCurve::RationalQuadratic{..}){1e-6}else{0.};
                super::curve_solver::weight(source,*index).is_some_and(|w| *w>floor)
                    && matches!(entity(*parameter), Some(GeometricEntity::Parameter(p))
                        if !p.periodic && p.minimum>floor && (p.minimum..=p.maximum).contains(&p.value))
            }
            Self::NormalAxis {entity:id,axis} =>
                line(*axis) && entity(*id).and_then(super::curve_solver::normal).is_some(),
            Self::CurveDirection {curve,parameter:at,axis,..} => line(*axis) && parameter(*curve,*at),
            Self::CurveLengthRelation {
                curve_a,
                curve_b,
                ratio,
                offset_m,
            } => curve(*curve_a) && curve(*curve_b) && positive(*ratio) && finite(*offset_m),
            Self::EqualAnglePoints {
                a0,
                apex_a,
                a1,
                b0,
                apex_b,
                b1,
                branch_a,
                branch_b,
                plane_normal,
            } => {
                all_points([*a0, *apex_a, *a1, *b0, *apex_b, *b1], &exact_point)
                    && a0 != apex_a
                    && a1 != apex_a
                    && b0 != apex_b
                    && b1 != apex_b
                    && valid_angle_branch(*branch_a, *plane_normal)
                    && valid_angle_branch(*branch_b, *plane_normal)
            }
            Self::CurveLength {
                curve: value,
                length,
            } => curve(*value) && positive(*length),
            Self::CurveControlPoint {
                curve: value,
                control,
                point: target,
            } => {
                curve(*value)
                    && exact_point(*target)
                    && matches!(entity(*value), Some(GeometricEntity::Curve(curve)) if curve.control_point(*control).is_some())
            }
        };
        (!valid).then_some("约束实体类型或目标数值不符合合同")
    }
}

fn is_point_like(entity: &GeometricEntity) -> bool {
    matches!(
        entity,
        GeometricEntity::Point(_)
            | GeometricEntity::Line { .. }
            | GeometricEntity::Circle { .. }
            | GeometricEntity::Arc { .. }
    )
}

fn all_points<const N: usize>(ids: [EntityId; N], predicate: &impl Fn(EntityId) -> bool) -> bool {
    ids.into_iter().all(predicate)
}

fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::ONE / T::ZERO
}

fn positive<T: FloatScalar>(value: T) -> bool {
    finite(value) && value > T::ZERO
}

fn valid_normal(normal: XYZ<f32>) -> bool {
    finite(normal.x) && finite(normal.y) && finite(normal.z) && normal.length() > 1.0e-8
}

fn valid_angle(value: f32, branch: super::AngleBranch, normal: XYZ<f32>) -> bool {
    use super::AngleBranch;
    let in_range = match branch {
        AngleBranch::Minor => (0.0..=core::f32::consts::PI).contains(&value),
        AngleBranch::Reflex => (core::f32::consts::PI..=core::f32::consts::TAU).contains(&value),
        AngleBranch::CounterClockwise | AngleBranch::Clockwise => {
            (0.0..=core::f32::consts::TAU).contains(&value)
        }
    };
    finite(value) && in_range && valid_normal(normal)
}

fn valid_angle_branch(branch: super::AngleBranch, normal: XYZ<f32>) -> bool {
    matches!(
        branch,
        super::AngleBranch::Minor
            | super::AngleBranch::Reflex
            | super::AngleBranch::CounterClockwise
            | super::AngleBranch::Clockwise
    ) && valid_normal(normal)
}
