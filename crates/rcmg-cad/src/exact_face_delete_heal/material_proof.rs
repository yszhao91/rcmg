//! 删除面 healing 的局部材料变化证明。

use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, EdgeId, FaceId, TessellationError, TessellationOptions, tessellate_edge,
};

use crate::{ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, execute_analytic_boolean};

use super::ExactDeleteFaceHealError;

#[derive(Debug, Clone, Copy)]
struct Bounds3 {
    minimum: XYZ<f32>,
    maximum: XYZ<f32>,
}

impl Bounds3 {
    fn from_points(points: impl IntoIterator<Item = XYZ<f32>>) -> Option<Self> {
        let mut points = points.into_iter();
        let first = points.next()?;
        let mut bounds = Self {
            minimum: first,
            maximum: first,
        };
        for point in points {
            bounds.minimum.x = bounds.minimum.x.min(point.x);
            bounds.minimum.y = bounds.minimum.y.min(point.y);
            bounds.minimum.z = bounds.minimum.z.min(point.z);
            bounds.maximum.x = bounds.maximum.x.max(point.x);
            bounds.maximum.y = bounds.maximum.y.max(point.y);
            bounds.maximum.z = bounds.maximum.z.max(point.z);
        }
        Some(bounds)
    }

    fn expanded(self, distance: f32) -> Self {
        let delta = XYZ::new(distance, distance, distance);
        Self {
            minimum: self.minimum - delta,
            maximum: self.maximum + delta,
        }
    }

    fn contains(self, other: Self) -> bool {
        other.minimum.x >= self.minimum.x
            && other.minimum.y >= self.minimum.y
            && other.minimum.z >= self.minimum.z
            && other.maximum.x <= self.maximum.x
            && other.maximum.y <= self.maximum.y
            && other.maximum.z <= self.maximum.z
    }
}

/// 证明候选与源实体的每个对称差实体都局限于一个选中面分量。
pub(super) fn prove_local_symmetric_difference(
    source: &BRepTopology,
    source_solid_index: usize,
    candidate: &BRepTopology,
    selected_components: &[Vec<FaceId>],
    tolerance: f32,
) -> Result<(), ExactDeleteFaceHealError> {
    let options = TessellationOptions {
        chord_tolerance: tolerance,
        max_curve_depth: 16,
    };
    let influence = selected_components
        .iter()
        .map(|faces| {
            bounds_for_faces(source, faces, options).map(|bounds| bounds.expanded(tolerance * 4.0))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let difference = execute_analytic_boolean(
        source,
        source_solid_index,
        candidate,
        0,
        ExactBooleanOperation::SymmetricDifference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .map_err(|error| ExactDeleteFaceHealError::MaterialProofFailed(error.to_string()))?;
    for solid_index in 0..difference.pipeline.topology.solids.len() {
        let changed = bounds_for_solid(&difference.pipeline.topology, solid_index, options)?;
        if !influence.iter().any(|bounds| bounds.contains(changed)) {
            return Err(ExactDeleteFaceHealError::NonLocalMaterialChange);
        }
    }
    Ok(())
}

fn bounds_for_faces(
    topology: &BRepTopology,
    faces: &[FaceId],
    options: TessellationOptions,
) -> Result<Bounds3, ExactDeleteFaceHealError> {
    let edges = face_edges(topology, faces)?;
    bounds_for_edges(topology, &edges, options)
}

fn bounds_for_solid(
    topology: &BRepTopology,
    solid_index: usize,
    options: TessellationOptions,
) -> Result<Bounds3, ExactDeleteFaceHealError> {
    let solid = topology
        .solids
        .get(solid_index)
        .ok_or(ExactDeleteFaceHealError::InvalidTopology)?;
    let mut faces = topology
        .shells
        .get(solid.outer_shell.0)
        .ok_or(ExactDeleteFaceHealError::InvalidTopology)?
        .faces
        .clone();
    for shell_id in &solid.inner_shells {
        let shell = topology
            .shells
            .get(shell_id.0)
            .ok_or(ExactDeleteFaceHealError::InvalidTopology)?;
        faces.extend(shell.faces.iter().copied());
    }
    bounds_for_faces(topology, &faces, options)
}

fn face_edges(
    topology: &BRepTopology,
    faces: &[FaceId],
) -> Result<Vec<EdgeId>, ExactDeleteFaceHealError> {
    let mut edges = BTreeSet::new();
    for face_id in faces {
        let face = topology
            .faces
            .get(face_id.0)
            .ok_or(ExactDeleteFaceHealError::InvalidTopology)?;
        for loop_id in core::iter::once(&face.outer_loop).chain(face.inner_loops.iter()) {
            let boundary = topology
                .loops
                .get(loop_id.0)
                .ok_or(ExactDeleteFaceHealError::InvalidTopology)?;
            edges.extend(boundary.edges.iter().map(|edge| edge.edge_id));
        }
    }
    Ok(edges.into_iter().collect())
}

fn bounds_for_edges(
    topology: &BRepTopology,
    edges: &[EdgeId],
    options: TessellationOptions,
) -> Result<Bounds3, ExactDeleteFaceHealError> {
    let mut points = Vec::new();
    for edge in edges {
        points.extend(tessellate_edge(topology, *edge, options).map_err(|error| {
            ExactDeleteFaceHealError::MaterialProofFailed(tessellation_error_message(error))
        })?);
    }
    Bounds3::from_points(points).ok_or(ExactDeleteFaceHealError::InvalidTopology)
}

fn tessellation_error_message(error: TessellationError) -> String {
    match error {
        TessellationError::ParameterDomain(source) => {
            alloc::format!("材料证明网格化参数域无效: {source}")
        }
        TessellationError::PrecisionLimit => {
            "材料证明网格化在细分上限或参数分辨率内未满足几何误差目标".into()
        }
        TessellationError::InvalidTopology(reason) => {
            alloc::format!("材料证明网格化拓扑无效: {reason}")
        }
        TessellationError::UnsupportedSurface(reason) => {
            alloc::format!("材料证明不支持目标曲面: {reason}")
        }
        TessellationError::InvalidTrim(reason) => {
            alloc::format!("材料证明裁剪域无效: {reason}")
        }
        TessellationError::InvalidPolygonTrim {
            reason,
            outer_vertex_count,
            hole_vertex_counts,
            ..
        } => alloc::format!(
            "材料证明多边形裁剪域无效: {reason}; 外环 {outer_vertex_count} 点, 孔环 {hole_vertex_counts:?}"
        ),
        TessellationError::Face { face_id, source } => alloc::format!(
            "材料证明面 {} 网格化失败: {}",
            face_id.0,
            tessellation_error_message(*source)
        ),
    }
}
