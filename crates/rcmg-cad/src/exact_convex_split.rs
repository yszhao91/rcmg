//! 闭合凸实体沿无限平面的双侧精确分割。

extern crate alloc;

use alloc::{string::String, vec, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;

use crate::{
    ConvexPlanarLoop, ExactConvexError, ExactConvexFace, ExactConvexSolid, ExactPlane,
    PlanarSplitError, PlanarSplitResult, split_convex_planar_loop,
};

/// 凸实体平面分割结果。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactConvexSplit {
    /// 分割平面负侧闭合实体。
    pub negative: Option<ExactConvexSolid>,
    /// 分割平面正侧闭合实体。
    pub positive: Option<ExactConvexSolid>,
    /// 真正穿过实体时形成的共享截面。
    pub section: Option<ConvexPlanarLoop>,
}

/// 凸实体分割错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactConvexSplitError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 封盖来源名称为空。
    MissingCapSource,
    /// 单个平面面域分裂失败。
    Face(PlanarSplitError),
    /// 分割截面退化。
    DegenerateSection,
    /// 分割后的凸实体验证失败。
    Solid(ExactConvexError),
}

impl fmt::Display for ExactConvexSplitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => formatter.write_str("凸实体分割容差必须是有限正数"),
            Self::MissingCapSource => formatter.write_str("凸实体分割封盖缺少稳定来源"),
            Self::Face(error) => write!(formatter, "凸实体面分裂失败: {error}"),
            Self::DegenerateSection => formatter.write_str("凸实体分割截面退化"),
            Self::Solid(error) => write!(formatter, "分割后的凸实体无效: {error}"),
        }
    }
}

/// 沿无限平面把闭合凸实体拆成两个闭合凸实体。
pub fn split_convex_solid(
    solid: &ExactConvexSolid,
    splitter: ExactPlane,
    cap_source: &str,
    tolerance: f32,
) -> Result<ExactConvexSplit, ExactConvexSplitError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactConvexSplitError::InvalidTolerance);
    }
    if cap_source.trim().is_empty() {
        return Err(ExactConvexSplitError::MissingCapSource);
    }
    let mut negative_faces = Vec::new();
    let mut positive_faces = Vec::new();
    let mut section_points = Vec::new();
    let mut has_negative = false;
    let mut has_positive = false;
    for face in &solid.faces {
        match split_convex_planar_loop(&face.boundary, splitter, tolerance)
            .map_err(ExactConvexSplitError::Face)?
        {
            PlanarSplitResult::Negative(boundary) => {
                has_negative = true;
                negative_faces.push(with_boundary(face, boundary));
            }
            PlanarSplitResult::Positive(boundary) => {
                has_positive = true;
                positive_faces.push(with_boundary(face, boundary));
            }
            PlanarSplitResult::Coplanar(boundary) => {
                let center = solid_centroid(solid);
                if splitter.signed_distance(center) <= 0.0 {
                    negative_faces.push(with_boundary(face, boundary));
                } else {
                    positive_faces.push(with_boundary(face, boundary));
                }
            }
            PlanarSplitResult::Split {
                positive,
                negative,
                section,
            } => {
                has_negative = true;
                has_positive = true;
                negative_faces.push(with_boundary(face, negative));
                positive_faces.push(with_boundary(face, positive));
                push_unique(&mut section_points, section[0], tolerance);
                push_unique(&mut section_points, section[1], tolerance);
            }
        }
    }
    if !has_positive {
        return Ok(ExactConvexSplit {
            negative: Some(solid.clone()),
            positive: None,
            section: None,
        });
    }
    if !has_negative {
        return Ok(ExactConvexSplit {
            negative: None,
            positive: Some(solid.clone()),
            section: None,
        });
    }
    if section_points.len() < 3 {
        return Err(ExactConvexSplitError::DegenerateSection);
    }
    sort_on_plane(&mut section_points, splitter);
    let negative_cap = ConvexPlanarLoop::new(section_points.clone(), splitter, tolerance)
        .map_err(ExactConvexSplitError::Face)?;
    let positive_plane = ExactPlane {
        origin: splitter.origin,
        normal: splitter.normal * -1.0,
        offset: -splitter.offset,
    };
    // 两侧封盖的外法向相反，边界绕序也必须反转。
    section_points.reverse();
    let positive_cap = ConvexPlanarLoop::new(section_points, positive_plane, tolerance)
        .map_err(ExactConvexSplitError::Face)?;
    negative_faces.push(ExactConvexFace {
        source_names: vec![String::from(cap_source)],
        boundary: negative_cap.clone(),
    });
    positive_faces.push(ExactConvexFace {
        source_names: vec![String::from(cap_source)],
        boundary: positive_cap,
    });
    let negative =
        ExactConvexSolid::new(negative_faces, tolerance).map_err(ExactConvexSplitError::Solid)?;
    let positive =
        ExactConvexSolid::new(positive_faces, tolerance).map_err(ExactConvexSplitError::Solid)?;
    Ok(ExactConvexSplit {
        negative: Some(negative),
        positive: Some(positive),
        section: Some(negative_cap),
    })
}

fn with_boundary(face: &ExactConvexFace, boundary: ConvexPlanarLoop) -> ExactConvexFace {
    ExactConvexFace {
        source_names: face.source_names.clone(),
        boundary,
    }
}

fn solid_centroid(solid: &ExactConvexSolid) -> XYZ<f32> {
    let mut sum = XYZ::new(0.0, 0.0, 0.0);
    let mut count = 0_usize;
    for point in solid
        .faces
        .iter()
        .flat_map(|face| face.boundary.vertices.iter().copied())
    {
        sum += point;
        count += 1;
    }
    sum / count.max(1) as f32
}

fn sort_on_plane(points: &mut [XYZ<f32>], plane: ExactPlane) {
    let center = points
        .iter()
        .copied()
        .fold(XYZ::new(0.0, 0.0, 0.0), |sum, point| sum + point)
        / points.len() as f32;
    let reference = if plane.normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let u = normalized(cross(reference, plane.normal));
    let v = cross(plane.normal, u);
    points.sort_by(|a, b| {
        let delta_a = *a - center;
        let delta_b = *b - center;
        dot(delta_a, v)
            .atan2(dot(delta_a, u))
            .total_cmp(&dot(delta_b, v).atan2(dot(delta_b, u)))
    });
}

fn push_unique(points: &mut Vec<XYZ<f32>>, point: XYZ<f32>, tolerance: f32) {
    if points
        .iter()
        .all(|other| magnitude(*other - point) > tolerance)
    {
        points.push(point);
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
