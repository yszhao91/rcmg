//! 尖角斜接和圆滑偏移法向策略。

use alloc::{vec, vec::Vec};
use rcmg_core::{FloatScalar, XYZ};

use super::vector::{cross, dot, normalize, zero};
use super::{CornerType, ShellError};

pub(super) fn offset_directions<T: FloatScalar>(
    vertices: &[XYZ<T>],
    faces: &[[usize; 3]],
    corner_type: CornerType,
) -> Result<Vec<XYZ<T>>, ShellError> {
    let mut area_sums = vec![zero(); vertices.len()];
    let mut unit_normals = vec![Vec::<XYZ<T>>::new(); vertices.len()];

    for face in faces {
        let raw = cross(
            vertices[face[1]] - vertices[face[0]],
            vertices[face[2]] - vertices[face[0]],
        );
        let unit = normalize(raw).ok_or(ShellError::OffsetFailed)?;
        for index in face {
            area_sums[*index] += raw;
            unit_normals[*index].push(unit);
        }
    }

    area_sums
        .into_iter()
        .zip(unit_normals)
        .map(|(area_sum, incident)| {
            if incident.is_empty() {
                return Ok(zero());
            }
            match corner_type {
                CornerType::Rounded => normalize(area_sum).ok_or(ShellError::OffsetFailed),
                CornerType::Sharp => sharp_miter_direction(&incident),
            }
        })
        .collect()
}

fn sharp_miter_direction<T: FloatScalar>(
    incident_normals: &[XYZ<T>],
) -> Result<XYZ<T>, ShellError> {
    let sum = incident_normals
        .iter()
        .copied()
        .fold(zero(), |sum, normal| sum + normal);
    let direction = normalize(sum).ok_or(ShellError::OffsetFailed)?;
    let mut minimum_alignment = T::ONE;
    for normal in incident_normals {
        minimum_alignment = minimum_alignment.min(dot(direction, *normal).abs());
    }
    if minimum_alignment <= T::ZERO {
        return Err(ShellError::OffsetFailed);
    }
    Ok(direction / minimum_alignment)
}
