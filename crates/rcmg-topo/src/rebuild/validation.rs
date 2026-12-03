//! 只判严格零面积，复用公共认证谓词，不引入第二套面积阈值。
use super::{TopologyMesh, TopologyRebuildError};
use rcmg_core::XYZ;
use rcmg_geometry::certified_predicates::{PredicateSign, orient2d_sign};

pub(super) fn is_degenerate(
    points: [XYZ<f32>; 3],
    face: usize,
) -> Result<bool, TopologyRebuildError> {
    if points
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
    {
        return Err(TopologyRebuildError::NonFiniteVertex { face });
    }
    let points = points.map(|p| [f64::from(p.x), f64::from(p.y), f64::from(p.z)]);
    // 三维三点共线当且仅当三个坐标平面的有向投影面积全部严格为零。
    // 公共谓词的已认证数值域包含所有有限 f32 精确提升到 f64 的输入。
    for (x, y) in [(0, 1), (0, 2), (1, 2)] {
        let [a, b, c] = points.map(|p| [p[x], p[y]]);
        let sign = orient2d_sign(a, b, c)
            .map_err(|cause| TopologyRebuildError::PredicateFailed { face, cause })?
            .sign;
        if sign != PredicateSign::Zero {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn face_is_degenerate(
    mesh: &TopologyMesh,
    face: usize,
) -> Result<bool, TopologyRebuildError> {
    let mut points = [XYZ::ZERO; 3];
    for (corner, vertex) in mesh.faces[face].vertices.into_iter().enumerate() {
        points[corner] = *mesh
            .vertices
            .get(vertex)
            .ok_or(TopologyRebuildError::InvalidVertexIndex { face, vertex })?;
    }
    is_degenerate(points, face)
}
