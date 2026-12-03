//! 秩诊断的来源准入；在空系统/零自由度快捷返回之前检查，避免非法来源消失。
use crate::{
    constraint::{Constraint, ConstraintType},
    geometric::GeometricConstraint,
    inertia::RigidBodyState,
};
use rcmg_core::XYZ;
use rcmg_linalg::LinearAlgebraError;

pub(super) fn validate(
    constraints: &[Constraint],
    bodies: &[RigidBodyState],
) -> Result<(), LinearAlgebraError> {
    for body in bodies {
        if !body.inv_mass.is_finite() || !vectors_finite(&[body.position]) {
            return Err(LinearAlgebraError::NonFiniteInput);
        }
        if body.inv_mass < 0.0 {
            return Err(LinearAlgebraError::InvalidOptions);
        }
    }
    for constraint in constraints {
        // 所有已提供引用必须有效，不能依赖Jacobian的缺列跳过逻辑隐藏坏索引。
        if constraint
            .body_indices
            .iter()
            .any(|&index| index >= bodies.len())
        {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let finite = match &constraint.constraint_type {
            ConstraintType::Contact { contact, .. } => {
                vectors_finite(&[contact.position, contact.normal])
            }
            ConstraintType::Joint {
                anchor_a, anchor_b, ..
            } => vectors_finite(&[*anchor_a, *anchor_b]),
            ConstraintType::Geometric { constraint } => geometric_finite(constraint),
            // 本片不改变自定义/Lock的既有Jacobian语义，也不验证动力学状态。
            ConstraintType::Custom { .. } => true,
        };
        if !finite {
            return Err(LinearAlgebraError::NonFiniteInput);
        }
    }
    Ok(())
}

fn vectors_finite(vectors: &[XYZ<f32>]) -> bool {
    vectors
        .iter()
        .all(|value| value.x.is_finite() && value.y.is_finite() && value.z.is_finite())
}

/// 检查现有几何记录的有限数值，不实现新残差/导数或改变约束维度。
fn geometric_finite(constraint: &GeometricConstraint) -> bool {
    match constraint {
        GeometricConstraint::PointOnPlane {
            point,
            plane_origin,
            plane_normal,
        } => vectors_finite(&[*point, *plane_origin, *plane_normal]),
        GeometricConstraint::PointOnLine {
            point,
            line_origin,
            line_direction,
        } => vectors_finite(&[*point, *line_origin, *line_direction]),
        GeometricConstraint::Distance {
            point1,
            point2,
            distance,
        } => vectors_finite(&[*point1, *point2]) && distance.is_finite(),
        GeometricConstraint::Parallel { vector1, vector2 }
        | GeometricConstraint::Perpendicular { vector1, vector2 } => {
            vectors_finite(&[*vector1, *vector2])
        }
        GeometricConstraint::Angle {
            vector1,
            vector2,
            angle,
        } => vectors_finite(&[*vector1, *vector2]) && angle.is_finite(),
        GeometricConstraint::Tangent {
            point1,
            point2,
            normal,
            radius1,
            radius2,
        } => {
            vectors_finite(&[*point1, *point2, *normal])
                && radius1.is_finite()
                && radius2.is_finite()
        }
        GeometricConstraint::Concentric {
            center1,
            center2,
            axis_direction,
        } => vectors_finite(&[*center1, *center2, *axis_direction]),
        GeometricConstraint::Coincident {
            point1,
            point2,
            normal,
        } => {
            vectors_finite(&[*point1, *point2])
                && normal.is_none_or(|normal| vectors_finite(&[normal]))
        }
        GeometricConstraint::Symmetric {
            point1,
            point2,
            plane_origin,
            plane_normal,
        } => vectors_finite(&[*point1, *point2, *plane_origin, *plane_normal]),
        GeometricConstraint::Lock => true,
    }
}
