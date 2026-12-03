//! 实体边过渡使用的小型三维线性代数。

use rcmg_core::XYZ;
use rcmg_linalg::{NormalEquation3Options, solve_normal_equations_3};

#[derive(Debug, Clone, Copy)]
pub(super) struct ArcBoundary {
    pub origin: XYZ<f32>,
    pub side_a: XYZ<f32>,
    pub side_b: XYZ<f32>,
    pub direction_a: XYZ<f32>,
    pub direction_b: XYZ<f32>,
    pub radius: f32,
}

pub(super) fn dot(left: XYZ<f32>, right: XYZ<f32>) -> f32 {
    left.x * right.x + left.y * right.y + left.z * right.z
}
pub(super) fn cross(left: XYZ<f32>, right: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        left.y * right.z - left.z * right.y,
        left.z * right.x - left.x * right.z,
        left.x * right.y - left.y * right.x,
    )
}
pub(super) fn unit(value: XYZ<f32>, tolerance: f32) -> Option<XYZ<f32>> {
    let length = dot(value, value).sqrt();
    (length > tolerance).then(|| value * (1.0 / length))
}
pub(super) fn solve_offsets(constraints: &[(XYZ<f32>, f32)], tolerance: f32) -> Option<XYZ<f32>> {
    let regularization = tolerance.max(1.0e-8);
    let equations = constraints
        .iter()
        .map(|(direction, distance)| ([direction.x, direction.y, direction.z], *distance))
        .collect::<Vec<_>>();
    let report = solve_normal_equations_3(
        &equations,
        NormalEquation3Options {
            diagonal_regularization: regularization,
            pivot_tolerance: regularization * regularization,
        },
    )
    .ok()?;
    Some(XYZ::new(
        report.solution[0],
        report.solution[1],
        report.solution[2],
    ))
}
pub(super) fn orient(mut face: [usize; 3], vertices: &[XYZ<f32>], desired: XYZ<f32>) -> [usize; 3] {
    let normal = cross(
        vertices[face[1]] - vertices[face[0]],
        vertices[face[2]] - vertices[face[0]],
    );
    if dot(normal, desired) < 0.0 {
        face.swap(1, 2);
    }
    face
}
pub(super) fn arc_point(boundary: ArcBoundary, parameter: f32, tolerance: f32) -> Option<XYZ<f32>> {
    let angle = dot(boundary.direction_a, boundary.direction_b)
        .clamp(-1.0, 1.0)
        .acos();
    let bisector = unit(boundary.direction_a + boundary.direction_b, tolerance)?;
    let center = boundary.origin + bisector * (boundary.radius / (angle * 0.5).sin());
    let radial_a = unit(boundary.side_a - center, tolerance)?;
    let radial_b = unit(boundary.side_b - center, tolerance)?;
    let arc = dot(radial_a, radial_b).clamp(-1.0, 1.0).acos();
    let sine = arc.sin();
    let radial = if sine.abs() <= tolerance {
        unit(
            radial_a * (1.0 - parameter) + radial_b * parameter,
            tolerance,
        )?
    } else {
        radial_a * (((1.0 - parameter) * arc).sin() / sine)
            + radial_b * ((parameter * arc).sin() / sine)
    };
    Some(center + radial * boundary.radius)
}
