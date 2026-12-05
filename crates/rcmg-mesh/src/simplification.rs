//! 带拓扑和特征保护的索引三角网格简化。

mod qem;
mod quadric;
mod topology;
pub(crate) mod weld;

mod model;
pub use model::{
    IndexedTriangleMesh, MeshSimplificationError, MeshSimplificationOptions,
    MeshSimplificationReport, MeshSimplificationResult,
};
mod budget;
pub use budget::{MeshSimplificationLimits, simplify_indexed_triangle_mesh_with_limits};

/// 使用确定性 QEM 边折叠简化网格。
pub fn simplify_indexed_triangle_mesh(
    mesh: &IndexedTriangleMesh,
    options: MeshSimplificationOptions,
) -> Result<MeshSimplificationResult, MeshSimplificationError> {
    qem::simplify(mesh, options)
}

/// 计算与顶点位模式和三角形索引顺序相关的确定性 FNV-1a 指纹。
pub fn mesh_content_fingerprint(mesh: &IndexedTriangleMesh) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    for value in &mesh.vertices {
        for component in value {
            for byte in component.to_bits().to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
    }
    for triangle in &mesh.triangles {
        for index in triangle {
            for byte in (*index as u64).to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x100000001b3);
            }
        }
    }
    hash
}
