//! 从精确 B-Rep 邻接关系识别孔、内孔和圆柱凸台。

extern crate alloc;

use alloc::{collections::VecDeque, vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_surface::CylindricalSurface;
use rcmg_topo::{
    BRepFace, BRepTopology, CurveGeometry, FaceId, FaceOrientation, SurfaceGeometry,
};

#[cfg(test)]
mod tests;

/// 圆柱特征的拓扑语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CylindricalFeatureKind {
    /// 两端均从宿主面的内环开放。
    ThroughHole,
    /// 一端开放、另一端由外环平面封底。
    BlindHole,
    /// 内向圆柱，但端部条件不足以证明孔型。
    InternalBore,
    /// 外向圆柱且至少存在一个平面端盖。
    Boss,
    /// 其余外向圆柱区域。
    ExternalCylinder,
}

/// 一个由相连同轴圆柱面证明的局部特征。
#[derive(Debug, Clone, PartialEq)]
pub struct RecognizedCylindricalFeature {
    /// 识别语义。
    pub kind: CylindricalFeatureKind,
    /// 组成圆柱侧壁的面。
    pub lateral_faces: Vec<FaceId>,
    /// 作为孔口宿主的平面。
    pub opening_faces: Vec<FaceId>,
    /// 作为封底或凸台端盖的平面。
    pub cap_faces: Vec<FaceId>,
    /// 圆柱轴上的参考原点。
    pub origin: XYZ<f32>,
    /// 单位轴方向。
    pub axis: XYZ<f32>,
    /// 圆柱半径。
    pub radius: f32,
    /// 相对参考原点的最小轴向距离。
    pub minimum: f32,
    /// 相对参考原点的最大轴向距离。
    pub maximum: f32,
    /// 最小端是否被证明为孔口。
    pub minimum_open: bool,
    /// 最大端是否被证明为孔口。
    pub maximum_open: bool,
}

/// 局部特征识别失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CylindricalRecognitionError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 拓扑包含失效面、环、边或顶点引用。
    InvalidTopology,
    /// 圆柱轴退化。
    InvalidCylinder,
}

/// 识别全部相连同轴圆柱区域及其孔/凸台语义。
pub fn recognize_cylindrical_features(
    topology: &BRepTopology,
    tolerance: f32,
) -> Result<Vec<RecognizedCylindricalFeature>, CylindricalRecognitionError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(CylindricalRecognitionError::InvalidTolerance);
    }
    let face_edges = topology
        .faces
        .iter()
        .map(|face| face_edges(topology, face))
        .collect::<Result<Vec<_>, _>>()?;
    let mut edge_faces = vec![Vec::<FaceId>::new(); topology.edges.len()];
    for (face_index, edges) in face_edges.iter().enumerate() {
        for edge in edges {
            let owners = edge_faces
                .get_mut(*edge)
                .ok_or(CylindricalRecognitionError::InvalidTopology)?;
            let face = FaceId(face_index);
            if !owners.contains(&face) {
                owners.push(face);
            }
        }
    }
    let mut visited = vec![false; topology.faces.len()];
    let mut result = Vec::new();
    for seed in 0..topology.faces.len() {
        let Some(seed_surface) = cylinder(&topology.faces[seed], tolerance) else {
            continue;
        };
        if visited[seed] {
            continue;
        }
        let mut queue = VecDeque::from([seed]);
        let mut group = Vec::new();
        visited[seed] = true;
        while let Some(face_index) = queue.pop_front() {
            group.push(FaceId(face_index));
            for edge in &face_edges[face_index] {
                for neighbor in &edge_faces[*edge] {
                    if visited[neighbor.0] {
                        continue;
                    }
                    let face = &topology.faces[neighbor.0];
                    if face.orientation == topology.faces[seed].orientation
                        && cylinder(face, tolerance)
                            .is_some_and(|value| same_cylinder(seed_surface, value, tolerance))
                    {
                        visited[neighbor.0] = true;
                        queue.push_back(neighbor.0);
                    }
                }
            }
        }
        result.push(classify(
            topology,
            &face_edges,
            &edge_faces,
            &group,
            seed_surface,
            tolerance,
        )?);
    }
    Ok(result)
}

fn classify(
    topology: &BRepTopology,
    face_edges: &[Vec<usize>],
    edge_faces: &[Vec<FaceId>],
    group: &[FaceId],
    cylinder: CylindricalSurface<f32>,
    tolerance: f32,
) -> Result<RecognizedCylindricalFeature, CylindricalRecognitionError> {
    let axis_length = cylinder.axis.length();
    if !axis_length.is_finite() || axis_length <= tolerance {
        return Err(CylindricalRecognitionError::InvalidCylinder);
    }
    let axis = cylinder.axis / axis_length;
    let mut minimum = f32::INFINITY;
    let mut maximum = f32::NEG_INFINITY;
    let mut incidence = vec![0usize; topology.edges.len()];
    for face in group {
        for edge_index in &face_edges[face.0] {
            incidence[*edge_index] += 1;
            let edge = topology
                .edges
                .get(*edge_index)
                .ok_or(CylindricalRecognitionError::InvalidTopology)?;
            for vertex in [edge.start_vertex, edge.end_vertex] {
                let point = topology
                    .vertices
                    .get(vertex.0)
                    .ok_or(CylindricalRecognitionError::InvalidTopology)?
                    .point;
                let parameter = (point - cylinder.origin).dot(axis);
                minimum = minimum.min(parameter);
                maximum = maximum.max(parameter);
            }
        }
    }
    if !minimum.is_finite() || !maximum.is_finite() || maximum - minimum <= tolerance {
        return Err(CylindricalRecognitionError::InvalidCylinder);
    }
    let mut opening_faces = Vec::new();
    let mut cap_faces = Vec::new();
    let mut open = [false; 2];
    let mut capped = [false; 2];
    for (edge_index, _count) in incidence
        .iter()
        .enumerate()
        .filter(|(_, count)| **count == 1)
    {
        let edge = &topology.edges[edge_index];
        let start = topology.vertices[edge.start_vertex.0].point;
        let end = topology.vertices[edge.end_vertex.0].point;
        let axial = (((start + end) * 0.5) - cylinder.origin).dot(axis);
        let endpoint = if (axial - minimum).abs() <= tolerance {
            Some(0)
        } else if (axial - maximum).abs() <= tolerance {
            Some(1)
        } else {
            None
        };
        let Some(endpoint) = endpoint else { continue };
        for adjacent in &edge_faces[edge_index] {
            if group.contains(adjacent) {
                continue;
            }
            let face = topology
                .faces
                .get(adjacent.0)
                .ok_or(CylindricalRecognitionError::InvalidTopology)?;
            if !matches!(face.surface, SurfaceGeometry::Plane(_)) {
                continue;
            }
            match edge_location(topology, face, edge_index)? {
                Some(LoopLocation::Inner) => {
                    open[endpoint] = true;
                    push_unique(&mut opening_faces, *adjacent);
                }
                Some(LoopLocation::Outer) => {
                    capped[endpoint] = true;
                    push_unique(&mut cap_faces, *adjacent);
                }
                None => {}
            }
        }
    }
    let inward = topology.faces[group[0].0].orientation == FaceOrientation::Reversed;
    let kind = classify_kind(inward, open, capped);
    Ok(RecognizedCylindricalFeature {
        kind,
        lateral_faces: group.to_vec(),
        opening_faces,
        cap_faces,
        origin: cylinder.origin,
        axis,
        radius: cylinder.radius,
        minimum,
        maximum,
        minimum_open: open[0],
        maximum_open: open[1],
    })
}

/// 使用拓扑端部证据分类圆柱特征。
///
/// 精确拉伸产生的孔侧壁不要求依赖面方向编码；平面内环开口比曲面方向更强，
/// 因此通孔和盲孔必须优先由开口/封底组合证明。
fn classify_kind(
    inward: bool,
    open: [bool; 2],
    capped: [bool; 2],
) -> CylindricalFeatureKind {
    if open == [true, true] {
        CylindricalFeatureKind::ThroughHole
    } else if (open[0] && capped[1]) || (open[1] && capped[0]) {
        CylindricalFeatureKind::BlindHole
    } else if inward {
        CylindricalFeatureKind::InternalBore
    } else if capped[0] || capped[1] {
        CylindricalFeatureKind::Boss
    } else {
        CylindricalFeatureKind::ExternalCylinder
    }
}

#[derive(Clone, Copy)]
enum LoopLocation {
    Outer,
    Inner,
}

fn edge_location(
    topology: &BRepTopology,
    face: &BRepFace,
    edge_index: usize,
) -> Result<Option<LoopLocation>, CylindricalRecognitionError> {
    let outer = topology
        .loops
        .get(face.outer_loop.0)
        .ok_or(CylindricalRecognitionError::InvalidTopology)?;
    if outer.edges.iter().any(|edge| edge.edge_id.0 == edge_index) {
        return Ok(Some(LoopLocation::Outer));
    }
    for loop_id in &face.inner_loops {
        let inner = topology
            .loops
            .get(loop_id.0)
            .ok_or(CylindricalRecognitionError::InvalidTopology)?;
        if inner.edges.iter().any(|edge| edge.edge_id.0 == edge_index) {
            return Ok(Some(LoopLocation::Inner));
        }
    }
    Ok(None)
}

fn face_edges(
    topology: &BRepTopology,
    face: &BRepFace,
) -> Result<Vec<usize>, CylindricalRecognitionError> {
    let mut result = Vec::new();
    for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
        let loop_item = topology
            .loops
            .get(loop_id.0)
            .ok_or(CylindricalRecognitionError::InvalidTopology)?;
        for edge in &loop_item.edges {
            if topology.edges.get(edge.edge_id.0).is_none() {
                return Err(CylindricalRecognitionError::InvalidTopology);
            }
            if !result.contains(&edge.edge_id.0) {
                result.push(edge.edge_id.0);
            }
        }
    }
    Ok(result)
}

fn cylinder(face: &BRepFace, tolerance: f32) -> Option<CylindricalSurface<f32>> {
    match &face.surface {
        SurfaceGeometry::Cylinder(value) => Some(*value),
        SurfaceGeometry::CurveExtrusion { profile, direction } => {
            let direction_length = direction.length();
            if !direction_length.is_finite() || direction_length <= tolerance {
                return None;
            }
            let axis = *direction / direction_length;
            let (origin, normal, radius) = match profile {
                CurveGeometry::Arc { center, radius, .. } => {
                    (*center, XYZ::new(0.0, 0.0, 1.0), *radius)
                }
                CurveGeometry::CircularArc {
                    center,
                    normal,
                    radius,
                    ..
                } => (*center, *normal, *radius),
                _ => return None,
            };
            let normal_length = normal.length();
            if !radius.is_finite()
                || radius <= tolerance
                || !normal_length.is_finite()
                || normal_length <= tolerance
            {
                return None;
            }
            let profile_normal = normal / normal_length;
            if axis.cross(profile_normal).length() > tolerance {
                return None;
            }
            Some(CylindricalSurface::new(origin, axis, radius))
        }
        _ => None,
    }
}

fn same_cylinder(
    first: CylindricalSurface<f32>,
    second: CylindricalSurface<f32>,
    tolerance: f32,
) -> bool {
    let first_axis = first.axis.normalize();
    let second_axis = second.axis.normalize();
    let delta = second.origin - first.origin;
    (first.radius - second.radius).abs() <= tolerance
        && first_axis.cross(second_axis).length() <= tolerance
        && (delta - first_axis * delta.dot(first_axis)).length() <= tolerance
}

fn push_unique(values: &mut Vec<FaceId>, value: FaceId) {
    if !values.contains(&value) {
        values.push(value);
    }
}
