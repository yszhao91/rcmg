//! 面向专业视口的显示派生数据及静态装配。
mod analysis;
mod normals;
#[cfg(test)]
mod source_tests;
#[cfg(test)]
mod tests;
mod topology;
mod types;
mod validation;
use crate::IndexedTriangleMesh;
use crate::simplification::weld::{ExactCoordinateWeld, MetricWeld};
pub use types::{MeshPresentation, MeshPresentationError, MeshPresentationOptions};

/// 保留原Metric焊接/f32法线合同的显示分析入口。
pub fn build_mesh_presentation(
    mesh: &IndexedTriangleMesh,
    options: MeshPresentationOptions,
) -> Result<MeshPresentation, MeshPresentationError> {
    analysis::build::<f32, MetricWeld>(mesh, options)
}

/// 给定源网格的精确坐标身份及宽标量法线；不按近距离吞掉正三角。
/// tolerance仍须有效正数；原repair_winding选项不变，权威BRep应显式false。
/// 不保留部分退化源输出；极端数字资格不能通过时明确InvalidMesh，不伪造法线。
pub fn build_source_mesh_presentation(
    mesh: &IndexedTriangleMesh,
    options: MeshPresentationOptions,
) -> Result<MeshPresentation, MeshPresentationError> {
    analysis::build::<f64, ExactCoordinateWeld>(mesh, options)
}
