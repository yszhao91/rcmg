//! 显示路径沿用尽力绕序；权威物理路径另外检查同一Owner报告。
use crate::IndexedTriangleMesh;
pub(super) use crate::orientation::{order, triangle_edges};
use alloc::vec::Vec;
pub(super) fn orient_triangles(mesh: &IndexedTriangleMesh) -> Vec<[usize; 3]> {
    match crate::orientation::orient_triangle_winding_with_work(&mesh.triangles, &mut |_| {
        Ok::<_, core::convert::Infallible>(())
    }) {
        Ok(report) => report.triangles,
        Err(e) => match e {},
    }
}
