//! Y向上的轨道配方标架；通用向量与盒网格分别归Core和Mesh。
use super::types::RailwayTrackError;
use rcmg_core::{Mat3, XYZ};
use rcmg_geometry::OBB;
use rcmg_mesh::{
    primitives::{append_obb_mesh, BoxMeshError},
    IndexedTriangleMesh,
};

pub(super) fn track_frame(forward: XYZ<f64>) -> Option<Mat3<f64>> {
    let right = unit(XYZ::Y.cross(forward))?;
    let up = unit(forward.cross(right))?;
    Some(Mat3::from_cols(right, up, forward))
}
fn unit(value: XYZ<f64>) -> Option<XYZ<f64>> {
    // 保留原标架1e-10退化阈值；不套用另一归一化接口的不同阈值。
    let length = value.length();
    (length.is_finite() && length > 1.0e-10).then(|| value * (1.0 / length))
}
pub(super) fn add_box(
    mesh: &mut IndexedTriangleMesh,
    cuboid: OBB<f64>,
    limit: usize,
) -> Result<(), RailwayTrackError> {
    append_obb_mesh(mesh, &cuboid, limit).map_err(|error| match error {
        BoxMeshError::InvalidBox => RailwayTrackError::InvalidPath,
        BoxMeshError::VertexBudget { requested, maximum } => {
            RailwayTrackError::MeshVertexBudget { requested, maximum }
        }
    })
}
