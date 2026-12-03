//! 属性形状、有限值与逐级总量预算；不在验证前克隆输入或分配输出通道。

use super::super::{CatmullClarkBudget, check};
use super::*;

pub(super) fn validate(
    mesh: &IndexedPolygonMesh,
    attributes: &CatmullClarkAttributes,
    corners: usize,
    options: CatmullClarkOptions,
    limits: CatmullClarkLimits,
    budget: CatmullClarkAttributeLimits,
) -> Result<(), Error> {
    if [
        budget.max_uv_channels,
        budget.max_input_uv_values,
        budget.max_output_uv_values,
    ]
    .contains(&0)
    {
        return Err(Error::InvalidLimits);
    }
    check_attribute(
        CatmullClarkAttributeBudget::UvChannels,
        attributes.corner_uvs.len(),
        budget.max_uv_channels,
    )?;
    if let Some(materials) = &attributes.face_materials
        && materials.len() != mesh.faces.len()
    {
        return Err(Error::MaterialCount {
            expected: mesh.faces.len(),
            actual: materials.len(),
        });
    }
    let values = corners
        .checked_mul(attributes.corner_uvs.len())
        .ok_or(Error::SizeOverflow)?;
    check_attribute(
        CatmullClarkAttributeBudget::InputUvValues,
        values,
        budget.max_input_uv_values,
    )?;
    for (channel, uvs) in attributes.corner_uvs.iter().enumerate() {
        if uvs.len() != corners {
            return Err(Error::UvCount {
                channel,
                expected: corners,
                actual: uvs.len(),
            });
        }
        for (corner, value) in uvs.iter().enumerate() {
            if value.iter().any(|value| !value.is_finite()) {
                return Err(Error::NonFiniteUv { channel, corner });
            }
        }
    }
    let mut output_corners = corners;
    for _ in 0..options.iterations {
        check(
            CatmullClarkBudget::OutputFaces,
            output_corners,
            limits.max_output_faces,
        )?;
        output_corners = output_corners.checked_mul(4).ok_or(Error::SizeOverflow)?;
        check(
            CatmullClarkBudget::OutputCorners,
            output_corners,
            limits.max_output_corners,
        )?;
        let values = output_corners
            .checked_mul(attributes.corner_uvs.len())
            .ok_or(Error::SizeOverflow)?;
        check_attribute(
            CatmullClarkAttributeBudget::OutputUvValues,
            values,
            budget.max_output_uv_values,
        )?;
    }
    Ok(())
}

fn check_attribute(
    resource: CatmullClarkAttributeBudget,
    requested: usize,
    maximum: usize,
) -> Result<(), Error> {
    if requested > maximum {
        Err(Error::BudgetExceeded {
            resource,
            requested,
            maximum,
        })
    } else {
        Ok(())
    }
}
