//! 截面对应与放样网格装配。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_curve::{ClosedSectionError, ClosedSectionOptions, correspond_closed_sections};
use rcmg_mesh::triangulate_simple_polygon_3d;

use super::{LoftError, LoftParams, LoftResult};

/// 对可具有不同采样数和接缝位置的闭合轮廓执行放样。
pub fn loft<T: FloatScalar + Into<f64>>(params: LoftParams) -> Result<LoftResult<T>, LoftError> {
    if params.profiles.len() < 2 { return Err(LoftError::InsufficientProfiles); }
    let sections = params
        .profiles
        .into_iter()
        .map(|profile| profile.points.into_iter().map(|point| {
            XYZ::new(T::from_f32(point.x), T::from_f32(point.y), T::from_f32(point.z))
        }).collect())
        .collect::<Vec<_>>();
    skin_surfaces(&sections, params.closed)
}

/// 对离散闭合截面统一弧长采样、绕向和接缝后生成三角网格。
pub fn skin_surfaces<T: FloatScalar + Into<f64>>(
    sections: &[Vec<XYZ<T>>],
    closed: bool,
) -> Result<LoftResult<T>, LoftError> {
    if sections.len() < 2 { return Err(LoftError::InsufficientProfiles); }
    if sections.iter().any(|section| section.len() < 3) {
        return Err(LoftError::InsufficientProfilePoints);
    }
    let aligned = correspond_closed_sections(
        sections,
        ClosedSectionOptions {
            sample_count: None,
            tolerance: T::from_f32(1.0e-6),
            allow_reverse: true,
        },
    )
    .map_err(map_correspondence_error)?;
    build_mesh(aligned, closed)
}

fn build_mesh<T: FloatScalar + Into<f64>>(
    sections: Vec<Vec<XYZ<T>>>,
    closed: bool,
) -> Result<LoftResult<T>, LoftError> {
    let section_count = sections.len();
    let point_count = sections[0].len();
    let start_cap = triangulate_simple_polygon_3d(&sections[0], 1.0e-8)
        .map_err(|_| LoftError::InvalidProfile)?;
    let end_cap = triangulate_simple_polygon_3d(&sections[section_count - 1], 1.0e-8)
        .map_err(|_| LoftError::InvalidProfile)?;
    let mut vertices = Vec::with_capacity(section_count * point_count);
    for section in sections { vertices.extend(section); }
    let span_count = if closed { section_count } else { section_count - 1 };
    let mut indices = Vec::with_capacity(span_count * point_count * 6 + if closed { 0 } else { (point_count - 2) * 6 });
    for section in 0..span_count {
        let next_section = (section + 1) % section_count;
        for point in 0..point_count {
            let next_point = (point + 1) % point_count;
            let first = section * point_count + point;
            let second = section * point_count + next_point;
            let third = next_section * point_count + point;
            let fourth = next_section * point_count + next_point;
            indices.extend([first, second, third, second, fourth, third]);
        }
    }
    if !closed {
        for triangle in start_cap { indices.extend([triangle[0], triangle[2], triangle[1]]); }
        let end = (section_count - 1) * point_count;
        for triangle in end_cap { indices.extend(triangle.map(|index| end + index)); }
    }
    Ok(LoftResult { vertices, indices })
}

fn map_correspondence_error(error: ClosedSectionError) -> LoftError {
    match error {
        ClosedSectionError::InsufficientPoints => LoftError::InsufficientProfilePoints,
        ClosedSectionError::InsufficientSections => LoftError::InsufficientProfiles,
        ClosedSectionError::NonFiniteInput | ClosedSectionError::DegenerateSection => LoftError::InvalidProfile,
        ClosedSectionError::PathPreparation(error) => LoftError::PathPreparation(error),
    }
}
