//! 原网格/选项准入，保持默认合同。
use super::{MeshPresentationError, MeshPresentationOptions};
use crate::IndexedTriangleMesh;
pub(super) fn validate(
    mesh: &IndexedTriangleMesh,
    options: MeshPresentationOptions,
) -> Result<(), MeshPresentationError> {
    let angle_valid = |value: f32| value.is_finite() && (0.0..=180.0).contains(&value);
    if !options.weld_tolerance.is_finite()
        || options.weld_tolerance <= 0.0
        || !angle_valid(options.smooth_angle_degrees)
        || !angle_valid(options.feature_angle_degrees)
    {
        return Err(MeshPresentationError::InvalidOptions);
    }
    if mesh.vertices.is_empty()
        || mesh.triangles.is_empty()
        || mesh
            .vertices
            .iter()
            .flatten()
            .any(|value| !value.is_finite())
        || mesh.triangles.iter().any(|triangle| {
            triangle.iter().any(|index| *index >= mesh.vertices.len())
                || triangle[0] == triangle[1]
                || triangle[1] == triangle[2]
                || triangle[2] == triangle[0]
        })
    {
        return Err(MeshPresentationError::InvalidMesh);
    }
    Ok(())
}
