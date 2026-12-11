//! 凸平面实体的半空间表示与精确交集重建。

extern crate alloc;

use alloc::{string::String, vec::Vec};
use core::{cmp::Ordering, fmt};
use rcmg_core::XYZ;

use crate::{ConvexPlanarLoop, ExactPlane, PlanarSplitError};

/// 带来源追踪的凸实体平面面。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactConvexFace {
    /// 对该面有贡献的稳定来源。
    pub source_names: Vec<String>,
    /// 平面凸外环。
    pub boundary: ConvexPlanarLoop,
}

/// 由外向平面半空间围成的闭合凸实体。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactConvexSolid {
    /// 实体边界面。
    pub faces: Vec<ExactConvexFace>,
}

/// 用于重建凸实体的一条带来源外向半空间。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactConvexHalfspace {
    /// 对该边界平面有贡献的稳定来源。
    pub source_names: Vec<String>,
    /// 外向平面；实体材料位于非正侧。
    pub plane: ExactPlane,
}

impl ExactConvexSolid {
    /// 验证并规范化凸实体，自动把所有面法向调整为朝外。
    pub fn new(mut faces: Vec<ExactConvexFace>, tolerance: f32) -> Result<Self, ExactConvexError> {
        validate_tolerance(tolerance)?;
        if faces.len() < 4 || faces.iter().any(|face| face.source_names.is_empty()) {
            return Err(ExactConvexError::InvalidFaceSet);
        }
        let centroid = vertex_centroid(&faces).ok_or(ExactConvexError::InvalidFaceSet)?;
        for face in &mut faces {
            if centroid_distance(face.boundary.plane, centroid) > 0.0 {
                face.boundary.vertices.reverse();
                face.boundary.plane.normal *= -1.0;
                face.boundary.plane.offset *= -1.0;
            }
        }
        let vertices = faces
            .iter()
            .flat_map(|face| face.boundary.vertices.iter().copied())
            .collect::<Vec<_>>();
        if faces.iter().any(|face| {
            vertices
                .iter()
                .any(|point| face.boundary.plane.signed_distance(*point) > tolerance)
        }) {
            return Err(ExactConvexError::NonConvexFaceSet);
        }
        if faces
            .iter()
            .any(|face| centroid_distance(face.boundary.plane, centroid).abs() <= tolerance as f64)
        {
            return Err(ExactConvexError::ZeroVolume);
        }
        Ok(Self { faces })
    }

    /// 使用全部外向半空间分类一个三维点。
    pub fn classify_point(
        &self,
        point: XYZ<f32>,
        tolerance: f32,
    ) -> Result<ConvexPointLocation, ExactConvexError> {
        validate_tolerance(tolerance)?;
        let mut boundary = false;
        for face in &self.faces {
            let distance = face.boundary.plane.signed_distance(point);
            if distance > tolerance {
                return Ok(ConvexPointLocation::Outside);
            }
            boundary |= distance.abs() <= tolerance;
        }
        Ok(if boundary {
            ConvexPointLocation::Boundary
        } else {
            ConvexPointLocation::Inside
        })
    }
}

/// 点相对于闭合凸实体的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvexPointLocation {
    /// 位于实体内部。
    Inside,
    /// 位于实体外部。
    Outside,
    /// 位于至少一个边界面的容差带内。
    Boundary,
}

/// 两个凸实体的交集结果。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactConvexIntersection {
    /// 实体没有公共点集。
    Empty,
    /// 只形成点、边或面，不构成三维实体。
    LowerDimensional,
    /// 形成有效闭合凸实体。
    Solid(ExactConvexSolid),
}

/// 凸实体构造或求交错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactConvexError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 面数、来源或边界不足以构成实体。
    InvalidFaceSet,
    /// 面集合不是同一个凸体的边界。
    NonConvexFaceSet,
    /// 面集合没有围成正体积。
    ZeroVolume,
    /// 重建面域失败。
    FaceRebuild(PlanarSplitError),
}

impl fmt::Display for ExactConvexError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => formatter.write_str("凸实体容差必须是有限正数"),
            Self::InvalidFaceSet => formatter.write_str("凸实体面集合不完整"),
            Self::NonConvexFaceSet => formatter.write_str("面集合不能围成同一个凸实体"),
            Self::ZeroVolume => formatter.write_str("凸实体没有形成正体积"),
            Self::FaceRebuild(error) => write!(formatter, "凸实体面重建失败: {error}"),
        }
    }
}

/// 使用全部外向半空间重建两个凸平面实体的精确交集。
pub fn intersect_convex_solids(
    first: &ExactConvexSolid,
    second: &ExactConvexSolid,
    tolerance: f32,
) -> Result<ExactConvexIntersection, ExactConvexError> {
    validate_tolerance(tolerance)?;
    let planes = canonical_planes(first.faces.iter().chain(&second.faces), tolerance);
    let mut vertices = Vec::new();
    for first_index in 0..planes.len() {
        for second_index in first_index + 1..planes.len() {
            for third_index in second_index + 1..planes.len() {
                let Some(point) = intersect_three_planes(
                    planes[first_index].plane,
                    planes[second_index].plane,
                    planes[third_index].plane,
                    tolerance,
                ) else {
                    continue;
                };
                if planes
                    .iter()
                    .all(|plane| plane.plane.signed_distance(point) <= tolerance)
                {
                    push_unique(&mut vertices, point, tolerance);
                }
            }
        }
    }
    if vertices.is_empty() {
        return Ok(ExactConvexIntersection::Empty);
    }
    if vertices.len() < 4 || !has_volume(&vertices, tolerance) {
        return Ok(ExactConvexIntersection::LowerDimensional);
    }
    let mut faces = Vec::new();
    for item in planes {
        let mut boundary = vertices
            .iter()
            .copied()
            .filter(|point| item.plane.signed_distance(*point).abs() <= tolerance)
            .collect::<Vec<_>>();
        if boundary.len() < 3 {
            continue;
        }
        sort_on_plane(&mut boundary, item.plane);
        let boundary = ConvexPlanarLoop::new(boundary, item.plane, tolerance)
            .map_err(ExactConvexError::FaceRebuild)?;
        faces.push(ExactConvexFace {
            source_names: item.source_names,
            boundary,
        });
    }
    classify_rebuilt_intersection(faces, tolerance)
}

/// 从任意外向半空间集合重建闭合凸实体。
pub fn rebuild_convex_solid_from_halfspaces(
    halfspaces: &[ExactConvexHalfspace],
    tolerance: f32,
) -> Result<ExactConvexIntersection, ExactConvexError> {
    validate_tolerance(tolerance)?;
    if halfspaces.len() < 4 || halfspaces.iter().any(|item| item.source_names.is_empty()) {
        return Err(ExactConvexError::InvalidFaceSet);
    }
    let mut planes = Vec::<SourcedPlane>::new();
    for halfspace in halfspaces {
        if let Some(existing) = planes.iter_mut().find(|item| {
            dot(item.plane.normal, halfspace.plane.normal) >= 1.0 - tolerance
                && (item.plane.offset - halfspace.plane.offset).abs() <= tolerance
        }) {
            for source in &halfspace.source_names {
                if !existing.source_names.contains(source) {
                    existing.source_names.push(source.clone());
                }
            }
        } else {
            planes.push(SourcedPlane {
                source_names: halfspace.source_names.clone(),
                plane: halfspace.plane,
            });
        }
    }
    let mut vertices = Vec::new();
    for first in 0..planes.len() {
        for second in first + 1..planes.len() {
            for third in second + 1..planes.len() {
                let Some(point) = intersect_three_planes(
                    planes[first].plane,
                    planes[second].plane,
                    planes[third].plane,
                    tolerance,
                ) else {
                    continue;
                };
                if planes
                    .iter()
                    .all(|item| item.plane.signed_distance(point) <= tolerance)
                {
                    push_unique(&mut vertices, point, tolerance);
                }
            }
        }
    }
    if vertices.is_empty() {
        return Ok(ExactConvexIntersection::Empty);
    }
    if vertices.len() < 4 || !has_volume(&vertices, tolerance) {
        return Ok(ExactConvexIntersection::LowerDimensional);
    }
    let mut faces = Vec::new();
    for item in planes {
        let mut boundary = vertices
            .iter()
            .copied()
            .filter(|point| item.plane.signed_distance(*point).abs() <= tolerance)
            .collect::<Vec<_>>();
        if boundary.len() < 3 {
            continue;
        }
        sort_on_plane(&mut boundary, item.plane);
        faces.push(ExactConvexFace {
            source_names: item.source_names,
            boundary: ConvexPlanarLoop::new(boundary, item.plane, tolerance)
                .map_err(ExactConvexError::FaceRebuild)?,
        });
    }
    classify_rebuilt_intersection(faces, tolerance)
}

fn classify_rebuilt_intersection(
    faces: Vec<ExactConvexFace>,
    tolerance: f32,
) -> Result<ExactConvexIntersection, ExactConvexError> {
    match ExactConvexSolid::new(faces, tolerance) {
        Ok(solid) => Ok(ExactConvexIntersection::Solid(solid)),
        Err(ExactConvexError::ZeroVolume) => Ok(ExactConvexIntersection::LowerDimensional),
        Err(error) => Err(error),
    }
}

#[derive(Debug, Clone)]
struct SourcedPlane {
    source_names: Vec<String>,
    plane: ExactPlane,
}

fn canonical_planes<'a>(
    faces: impl Iterator<Item = &'a ExactConvexFace>,
    tolerance: f32,
) -> Vec<SourcedPlane> {
    let mut result: Vec<SourcedPlane> = Vec::new();
    for face in faces {
        let plane = face.boundary.plane;
        if let Some(existing) = result.iter_mut().find(|item| {
            dot(item.plane.normal, plane.normal) >= 1.0 - tolerance
                && (item.plane.offset - plane.offset).abs() <= tolerance
        }) {
            for source in &face.source_names {
                if !existing.source_names.contains(source) {
                    existing.source_names.push(source.clone());
                }
            }
        } else {
            result.push(SourcedPlane {
                source_names: face.source_names.clone(),
                plane,
            });
        }
    }
    result
}

fn intersect_three_planes(
    first: ExactPlane,
    second: ExactPlane,
    third: ExactPlane,
    tolerance: f32,
) -> Option<XYZ<f32>> {
    let second_cross_third = cross(second.normal, third.normal);
    let denominator = dot(first.normal, second_cross_third);
    if denominator.abs() <= tolerance {
        return None;
    }
    Some(
        (second_cross_third * first.offset
            + cross(third.normal, first.normal) * second.offset
            + cross(first.normal, second.normal) * third.offset)
            / denominator,
    )
}

fn sort_on_plane(vertices: &mut [XYZ<f32>], plane: ExactPlane) {
    let center = vertices
        .iter()
        .copied()
        .fold(XYZ::new(0.0, 0.0, 0.0), |sum, point| sum + point)
        / vertices.len() as f32;
    let reference = if plane.normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let u = normalized(cross(reference, plane.normal));
    let v = cross(plane.normal, u);
    vertices.sort_by(|a, b| {
        let delta_a = *a - center;
        let delta_b = *b - center;
        let angle_a = dot(delta_a, v).atan2(dot(delta_a, u));
        let angle_b = dot(delta_b, v).atan2(dot(delta_b, u));
        angle_a.partial_cmp(&angle_b).unwrap_or(Ordering::Equal)
    });
}

// 面向判定点不是作者顶点；保留f64累计与平均，避免大平移下薄体中心舍入到边界外。
fn vertex_centroid(faces: &[ExactConvexFace]) -> Option<XYZ<f64>> {
    let mut sum = XYZ::new(0.0, 0.0, 0.0);
    let mut count = 0_usize;
    for point in faces
        .iter()
        .flat_map(|face| face.boundary.vertices.iter().copied())
    {
        sum += XYZ::new(point.x as f64, point.y as f64, point.z as f64);
        count += 1;
    }
    (count > 0).then_some(sum / count as f64)
}

fn centroid_distance(plane: ExactPlane, centroid: XYZ<f64>) -> f64 {
    XYZ::new(
        plane.normal.x as f64,
        plane.normal.y as f64,
        plane.normal.z as f64,
    )
    .dot(centroid)
        - plane.offset as f64
}

fn has_volume(vertices: &[XYZ<f32>], tolerance: f32) -> bool {
    let origin = vertices[0];
    for first in 1..vertices.len() {
        for second in first + 1..vertices.len() {
            for third in second + 1..vertices.len() {
                let volume = dot(
                    vertices[first] - origin,
                    cross(vertices[second] - origin, vertices[third] - origin),
                );
                if volume.abs() > tolerance * tolerance * tolerance {
                    return true;
                }
            }
        }
    }
    false
}

fn push_unique(vertices: &mut Vec<XYZ<f32>>, point: XYZ<f32>, tolerance: f32) {
    if vertices
        .iter()
        .all(|existing| magnitude(*existing - point) > tolerance)
    {
        vertices.push(point);
    }
}

fn validate_tolerance(tolerance: f32) -> Result<(), ExactConvexError> {
    if tolerance.is_finite() && tolerance > 0.0 {
        Ok(())
    } else {
        Err(ExactConvexError::InvalidTolerance)
    }
}

fn normalized(value: XYZ<f32>) -> XYZ<f32> {
    value / magnitude(value)
}

fn magnitude(value: XYZ<f32>) -> f32 {
    dot(value, value).sqrt()
}

fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
