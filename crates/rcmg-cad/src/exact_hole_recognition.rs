//! 将局部圆柱区域和相邻圆锥面组合为制造孔特征。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId, FaceOrientation, SurfaceGeometry};

use crate::exact_cylindrical_recognition::{
    CylindricalFeatureKind, RecognizedCylindricalFeature, recognize_cylindrical_features,
};

#[cfg(test)]
mod tests;

/// 孔的制造语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoleFeatureKind {
    /// 等径通孔。
    ThroughHole,
    /// 等径盲孔。
    BlindHole,
    /// 尚不能证明终止条件的内孔。
    InternalBore,
    /// 大直径圆柱沉孔连接较小孔径。
    Counterbore,
    /// 圆锥沉头连接圆柱孔径。
    Countersink,
    /// 两级以上但不满足标准沉孔语义的阶梯孔。
    SteppedBore,
}

/// 一个经拓扑邻接证明的孔特征。
#[derive(Debug, Clone, PartialEq)]
pub struct RecognizedHoleFeature {
    /// 孔语义。
    pub kind: HoleFeatureKind,
    /// 共轴圆柱级，按统一轴向参数排序。
    pub cylindrical_stages: Vec<RecognizedCylindricalFeature>,
    /// 构成沉头的圆锥面。
    pub countersink_faces: Vec<FaceId>,
    /// 沉头圆锥半角；非沉头时为空。
    pub countersink_half_angle: Option<f32>,
    /// 统一参考原点。
    pub origin: XYZ<f32>,
    /// 统一单位轴方向。
    pub axis: XYZ<f32>,
    /// 全部级的最小轴向范围。
    pub minimum: f32,
    /// 全部级的最大轴向范围。
    pub maximum: f32,
}

/// 孔识别失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoleRecognitionError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 输入拓扑或解析曲面无效。
    InvalidTopology,
}

/// 识别简单孔、沉孔、沉头孔和阶梯孔。
pub fn recognize_hole_features(
    topology: &BRepTopology,
    tolerance: f32,
) -> Result<Vec<RecognizedHoleFeature>, HoleRecognitionError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(HoleRecognitionError::InvalidTolerance);
    }
    let cylinders = recognize_cylindrical_features(topology, tolerance)
        .map_err(|_| HoleRecognitionError::InvalidTopology)?
        .into_iter()
        .filter(is_hole_candidate)
        .collect::<Vec<_>>();
    let face_edges = topology
        .faces
        .iter()
        .map(|face| {
            let mut edges = Vec::new();
            for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied())
            {
                let loop_item = topology
                    .loops
                    .get(loop_id.0)
                    .ok_or(HoleRecognitionError::InvalidTopology)?;
                for edge in &loop_item.edges {
                    if topology.edges.get(edge.edge_id.0).is_none() {
                        return Err(HoleRecognitionError::InvalidTopology);
                    }
                    if !edges.contains(&edge.edge_id.0) {
                        edges.push(edge.edge_id.0);
                    }
                }
            }
            Ok(edges)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut visited = vec![false; cylinders.len()];
    let mut result = Vec::new();
    for seed in 0..cylinders.len() {
        if visited[seed] {
            continue;
        }
        visited[seed] = true;
        let mut group = vec![seed];
        let mut cursor = 0;
        while cursor < group.len() {
            let current = group[cursor];
            cursor += 1;
            for candidate in 0..cylinders.len() {
                if !visited[candidate]
                    && connected_coaxial(&cylinders[current], &cylinders[candidate], tolerance)
                {
                    visited[candidate] = true;
                    group.push(candidate);
                }
            }
        }
        let seed_feature = &cylinders[seed];
        let origin = seed_feature.origin;
        let axis = seed_feature.axis;
        let mut stages = group
            .into_iter()
            .map(|index| cylinders[index].clone())
            .collect::<Vec<_>>();
        stages.sort_by(|first, second| {
            stage_interval(first, origin, axis)
                .0
                .total_cmp(&stage_interval(second, origin, axis).0)
        });
        let (minimum, maximum) = stages
            .iter()
            .map(|stage| stage_interval(stage, origin, axis))
            .fold((f32::INFINITY, f32::NEG_INFINITY), |range, item| {
                (range.0.min(item.0), range.1.max(item.1))
            });
        let lateral_faces = stages
            .iter()
            .flat_map(|stage| stage.lateral_faces.iter().copied())
            .collect::<Vec<_>>();
        let (countersink_faces, countersink_half_angle) = adjacent_countersink(
            topology,
            &face_edges,
            &lateral_faces,
            origin,
            axis,
            tolerance,
        )?;
        let kind = classify(&stages, !countersink_faces.is_empty());
        result.push(RecognizedHoleFeature {
            kind,
            cylindrical_stages: stages,
            countersink_faces,
            countersink_half_angle,
            origin,
            axis,
            minimum,
            maximum,
        });
    }
    Ok(result)
}

/// 判断圆柱特征是否具备可证明的孔语义。
///
/// `InternalBore` 只描述曲面朝向，外圆角的局部圆柱面也可能满足该条件；
/// 因此必须同时存在开口、端盖或边界开放证据，才允许进入孔特征分类。
fn is_hole_candidate(feature: &RecognizedCylindricalFeature) -> bool {
    match feature.kind {
        CylindricalFeatureKind::ThroughHole | CylindricalFeatureKind::BlindHole => true,
        CylindricalFeatureKind::InternalBore => {
            !feature.opening_faces.is_empty()
                || feature.minimum_open
                || feature.maximum_open
        }
        _ => false,
    }
}

fn classify(stages: &[RecognizedCylindricalFeature], countersink: bool) -> HoleFeatureKind {
    if countersink {
        return HoleFeatureKind::Countersink;
    }
    if stages.len() == 1 {
        return match stages[0].kind {
            CylindricalFeatureKind::ThroughHole => HoleFeatureKind::ThroughHole,
            CylindricalFeatureKind::BlindHole => HoleFeatureKind::BlindHole,
            _ => HoleFeatureKind::InternalBore,
        };
    }
    let largest = stages
        .iter()
        .max_by(|first, second| first.radius.total_cmp(&second.radius));
    if largest.is_some_and(|stage| stage.minimum_open || stage.maximum_open)
        && stages
            .iter()
            .any(|stage| largest.is_some_and(|largest| stage.radius < largest.radius))
    {
        HoleFeatureKind::Counterbore
    } else {
        HoleFeatureKind::SteppedBore
    }
}

fn connected_coaxial(
    first: &RecognizedCylindricalFeature,
    second: &RecognizedCylindricalFeature,
    tolerance: f32,
) -> bool {
    let axis = first.axis;
    let delta = second.origin - first.origin;
    if axis.cross(second.axis).length() > tolerance
        || (delta - axis * delta.dot(axis)).length() > tolerance
    {
        return false;
    }
    let first_range = stage_interval(first, first.origin, axis);
    let second_range = stage_interval(second, first.origin, axis);
    first_range.0 <= second_range.1 + tolerance && second_range.0 <= first_range.1 + tolerance
}

fn stage_interval(
    stage: &RecognizedCylindricalFeature,
    origin: XYZ<f32>,
    axis: XYZ<f32>,
) -> (f32, f32) {
    let first = (stage.origin + stage.axis * stage.minimum - origin).dot(axis);
    let second = (stage.origin + stage.axis * stage.maximum - origin).dot(axis);
    (first.min(second), first.max(second))
}

fn adjacent_countersink(
    topology: &BRepTopology,
    face_edges: &[Vec<usize>],
    lateral_faces: &[FaceId],
    origin: XYZ<f32>,
    axis: XYZ<f32>,
    tolerance: f32,
) -> Result<(Vec<FaceId>, Option<f32>), HoleRecognitionError> {
    let lateral_edges = lateral_faces
        .iter()
        .flat_map(|face| face_edges[face.0].iter().copied())
        .collect::<Vec<_>>();
    let mut faces = Vec::new();
    let mut angle = None;
    for (index, face) in topology.faces.iter().enumerate() {
        let SurfaceGeometry::Cone(cone) = &face.surface else {
            continue;
        };
        if face.orientation != FaceOrientation::Reversed
            || !face_edges[index]
                .iter()
                .any(|edge| lateral_edges.contains(edge))
        {
            continue;
        }
        let cone_axis = cone.axis.normalize();
        let delta = cone.apex - origin;
        if axis.cross(cone_axis).length() <= tolerance
            && (delta - axis * delta.dot(axis)).length() <= tolerance
        {
            faces.push(FaceId(index));
            angle = Some(cone.half_angle);
        }
    }
    Ok((faces, angle))
}
