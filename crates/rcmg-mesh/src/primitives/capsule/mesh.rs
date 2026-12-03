//! 胶囊网格采样所需的有界向量与环构建辅助函数。

use alloc::vec::Vec;

use super::{CapsuleMeshError, CapsuleMeshVertex};
pub(super) fn push_pole(
    vertices: &mut Vec<CapsuleMeshVertex>,
    position: [f32; 3],
    normal: [f32; 3],
    radial_segments: usize,
    top: bool,
) -> Result<u32, CapsuleMeshError> {
    let start = u32::try_from(vertices.len()).map_err(|_| CapsuleMeshError::OutputLimit)?;
    if position
        .into_iter()
        .chain(normal)
        .any(|value| !value.is_finite())
    {
        return Err(CapsuleMeshError::NonFiniteOutput);
    }
    for segment in 0..radial_segments {
        vertices.push(CapsuleMeshVertex {
            position,
            normal,
            uv: [
                (segment as f32 + 0.5) / radial_segments as f32,
                if top { 1.0 } else { 0.0 },
            ],
        });
    }
    Ok(start)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn push_ring(
    vertices: &mut Vec<CapsuleMeshVertex>,
    center: [f32; 3],
    axis: [f32; 3],
    u_axis: [f32; 3],
    v_axis: [f32; 3],
    radius: f64,
    theta: f64,
    v: f64,
    radial_segments: usize,
) -> Result<u32, CapsuleMeshError> {
    let start = u32::try_from(vertices.len()).map_err(|_| CapsuleMeshError::OutputLimit)?;
    let sin_theta = theta.sin();
    let cos_theta = theta.cos();
    for segment in 0..=radial_segments {
        let angle = core::f64::consts::TAU * segment as f64 / radial_segments as f64;
        let cos_phi = angle.cos();
        let sin_phi = angle.sin();
        let radial = add(scale(u_axis, cos_phi as f32), scale(v_axis, sin_phi as f32));
        let normal = add(
            scale(radial, cos_theta as f32),
            scale(axis, sin_theta as f32),
        );
        let position = add(
            add(center, scale(axis, (radius * sin_theta) as f32)),
            scale(radial, (radius * cos_theta) as f32),
        );
        if position
            .into_iter()
            .chain(normal)
            .any(|value| !value.is_finite())
        {
            return Err(CapsuleMeshError::NonFiniteOutput);
        }
        vertices.push(CapsuleMeshVertex {
            position,
            normal,
            uv: [segment as f32 / radial_segments as f32, v as f32],
        });
    }
    Ok(start)
}

pub(super) fn frame(axis: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let reference = if axis[0].abs() <= axis[1].abs() && axis[0].abs() <= axis[2].abs() {
        [1.0, 0.0, 0.0]
    } else if axis[1].abs() <= axis[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u_axis = normalize(cross(axis, reference));
    (u_axis, cross(axis, u_axis))
}

pub(super) fn add(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    [left[0] + right[0], left[1] + right[1], left[2] + right[2]]
}

pub(super) fn sub(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
}

pub(super) fn scale(vector: [f32; 3], amount: f32) -> [f32; 3] {
    [vector[0] * amount, vector[1] * amount, vector[2] * amount]
}

pub(super) fn cross(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

fn dot(left: [f32; 3], right: [f32; 3]) -> f64 {
    f64::from(left[0]) * f64::from(right[0])
        + f64::from(left[1]) * f64::from(right[1])
        + f64::from(left[2]) * f64::from(right[2])
}

pub(super) fn length(vector: [f32; 3]) -> f64 {
    dot(vector, vector).sqrt()
}

pub(super) fn normalize(vector: [f32; 3]) -> [f32; 3] {
    scale(vector, (1.0 / length(vector)) as f32)
}
