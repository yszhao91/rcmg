//! 扩展特征共享的依赖读取与网格边过渡适配。

use alloc::{string::ToString, vec::Vec};

use crate::mesh_blend::{
    MeshBlendParams, MeshBlendProfile, blend_mesh_edges, resolve_mesh_blend_selection,
};
use crate::parametric::{FeatureContext, FeatureError, FeatureId, FeatureResult};

pub(super) fn dependency<'a>(
    context: &'a FeatureContext<'a>,
    feature: FeatureId,
) -> Result<&'a FeatureResult, FeatureError> {
    context
        .get_dependency(feature)
        .ok_or(FeatureError::MissingDependency(feature))
}

pub(super) fn apply_edge_transition(
    base: &FeatureResult,
    edge_indices: &[usize],
    profile: MeshBlendProfile,
    tolerance: f32,
) -> Result<FeatureResult, FeatureError> {
    let faces = triangle_faces(base)?;
    let selection = resolve_mesh_blend_selection(&base.vertices, &faces, edge_indices, tolerance)
        .map_err(|error| FeatureError::GeometryError(error.to_string()))?;
    let result = blend_mesh_edges(
        &base.vertices,
        &faces,
        &selection.semantic_faces,
        &selection.selected_edges,
        &MeshBlendParams { profile, tolerance },
    )
    .map_err(|error| FeatureError::GeometryError(error.to_string()))?;
    Ok(FeatureResult::new(
        result.vertices,
        result.faces.into_iter().flatten().collect(),
    ))
}

fn triangle_faces(result: &FeatureResult) -> Result<Vec<[usize; 3]>, FeatureError> {
    let (triangles, remainder) = result.indices.as_chunks::<3>();
    if !remainder.is_empty() {
        return Err(FeatureError::GeometryError(
            "依赖特征的索引不是三角形列表".into(),
        ));
    }
    let faces = triangles.to_vec();
    if faces
        .iter()
        .flatten()
        .any(|index| *index >= result.vertices.len())
    {
        return Err(FeatureError::GeometryError(
            "依赖特征包含越界顶点索引".into(),
        ));
    }
    Ok(faces)
}
