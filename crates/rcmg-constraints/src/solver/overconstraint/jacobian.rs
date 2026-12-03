//! 约束语义到统一稠密 Jacobian 的映射。

use crate::{
    constraint::{Constraint, ConstraintType},
    inertia::RigidBodyState,
    solver::jacobian::ConstraintJacobian,
};
use rcmg_core::XYZ;
use rcmg_linalg::DenseMatrix;

pub(super) const DOF_PER_BODY: usize = 6;

pub(super) fn active_dof_count(bodies: &[RigidBodyState]) -> usize {
    bodies.iter().filter(|body| body.is_dynamic()).count() * DOF_PER_BODY
}

pub(super) fn build_full_jacobian(
    constraints: &[Constraint],
    bodies: &[RigidBodyState],
) -> DenseMatrix {
    let mut next_dynamic = 0;
    let body_columns = bodies
        .iter()
        .map(|body| {
            if body.is_dynamic() {
                let column = next_dynamic * DOF_PER_BODY;
                next_dynamic += 1;
                Some(column)
            } else {
                None
            }
        })
        .collect::<alloc::vec::Vec<_>>();
    let mut matrix = DenseMatrix::zeros(constraints.len(), next_dynamic * DOF_PER_BODY);
    for (row, constraint) in constraints.iter().enumerate() {
        let value = compute_constraint_jacobian(constraint, bodies);
        for (side, &body) in constraint.body_indices.iter().take(2).enumerate() {
            let Some(column) = body_columns.get(body).copied().flatten() else {
                continue;
            };
            let (linear, angular) = if side == 0 {
                (value.linear_a, value.angular_a)
            } else {
                (value.linear_b, value.angular_b)
            };
            for (offset, component) in [
                linear.x, linear.y, linear.z, angular.x, angular.y, angular.z,
            ]
            .into_iter()
            .enumerate()
            {
                matrix[(row, column + offset)] = f64::from(component);
            }
        }
    }
    matrix
}

fn compute_constraint_jacobian(
    constraint: &Constraint,
    bodies: &[RigidBodyState],
) -> ConstraintJacobian {
    match &constraint.constraint_type {
        ConstraintType::Contact { contact, .. } => ConstraintJacobian::point_to_point(
            body_offset(constraint, bodies, 0, contact.position),
            body_offset(constraint, bodies, 1, contact.position),
            contact.normal,
        ),
        ConstraintType::Joint {
            anchor_a, anchor_b, ..
        } => ConstraintJacobian::point_to_point(
            body_offset(constraint, bodies, 0, *anchor_a),
            body_offset(constraint, bodies, 1, *anchor_b),
            XYZ::new(1.0, 0.0, 0.0),
        ),
        ConstraintType::Geometric {
            constraint: geometric,
        } => compute_geometric_jacobian(geometric, bodies, &constraint.body_indices),
        ConstraintType::Custom { .. } => ConstraintJacobian::zero(),
    }
}

fn body_offset(
    constraint: &Constraint,
    bodies: &[RigidBodyState],
    side: usize,
    point: XYZ<f32>,
) -> XYZ<f32> {
    constraint
        .body_indices
        .get(side)
        .and_then(|index| bodies.get(*index))
        .map_or(XYZ::ZERO, |body| point - body.position)
}

fn compute_geometric_jacobian(
    constraint: &crate::geometric::GeometricConstraint,
    bodies: &[RigidBodyState],
    body_indices: &[usize],
) -> ConstraintJacobian {
    use crate::geometric::GeometricConstraint;
    let position = |side: usize| {
        body_indices
            .get(side)
            .and_then(|index| bodies.get(*index))
            .map_or(XYZ::ZERO, |body| body.position)
    };
    let first_position = position(0);
    let second_position = position(1);
    match constraint {
        GeometricConstraint::PointOnPlane {
            point,
            plane_origin,
            plane_normal,
        } => ConstraintJacobian::point_on_plane(
            *plane_origin - first_position,
            *point - second_position,
            plane_normal.normalize(),
        ),
        GeometricConstraint::PointOnLine {
            point,
            line_origin,
            line_direction,
        } => {
            let direction = line_direction.normalize();
            ConstraintJacobian::point_on_line(
                *line_origin - first_position,
                *point - second_position,
                direction,
                perpendicular(direction),
            )
        }
        GeometricConstraint::Distance { point1, point2, .. } => ConstraintJacobian::distance(
            *point1 - first_position,
            *point2 - second_position,
            (*point2 - *point1).normalize(),
        ),
        GeometricConstraint::Parallel { vector1, vector2 } => {
            let first = vector1.normalize();
            let second = vector2.normalize();
            let cross = first.cross(second);
            let normal = if cross.length_squared() < 1.0e-12 {
                perpendicular(first)
            } else {
                cross.normalize()
            };
            ConstraintJacobian::parallel(first, second, normal)
        }
        GeometricConstraint::Perpendicular { vector1, vector2 } => {
            ConstraintJacobian::perpendicular(vector1.normalize(), vector2.normalize())
        }
        GeometricConstraint::Angle {
            vector1,
            vector2,
            angle,
        } => ConstraintJacobian::angle(vector1.normalize(), vector2.normalize(), *angle),
        GeometricConstraint::Tangent {
            point1,
            point2,
            normal,
            ..
        } => ConstraintJacobian::tangent(
            *point1 - first_position,
            *point2 - second_position,
            normal.normalize(),
        ),
        GeometricConstraint::Concentric {
            center1,
            center2,
            axis_direction,
        } => {
            let axis = axis_direction.normalize();
            ConstraintJacobian::concentric(
                *center1 - first_position,
                *center2 - second_position,
                axis,
                perpendicular(axis),
            )
        }
        GeometricConstraint::Coincident {
            point1,
            point2,
            normal,
        } => {
            let first = *point1 - first_position;
            let second = *point2 - second_position;
            normal.map_or_else(
                || ConstraintJacobian::distance(first, second, (*point2 - *point1).normalize()),
                |value| ConstraintJacobian::point_on_plane(first, second, value.normalize()),
            )
        }
        GeometricConstraint::Symmetric {
            point1,
            point2,
            plane_normal,
            ..
        } => {
            let midpoint = (*point1 + *point2) * 0.5;
            ConstraintJacobian::point_on_plane(
                midpoint - first_position,
                midpoint - second_position,
                plane_normal.normalize(),
            )
        }
        GeometricConstraint::Lock => ConstraintJacobian::zero(),
    }
}

fn perpendicular(vector: XYZ<f32>) -> XYZ<f32> {
    let normalized = vector.normalize();
    if normalized.x.abs() < 0.9 {
        XYZ::new(1.0, 0.0, 0.0).cross(normalized).normalize()
    } else {
        XYZ::new(0.0, 1.0, 0.0).cross(normalized).normalize()
    }
}
