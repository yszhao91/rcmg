//! 胶囊解析参数曲面的离散采样与索引拓扑生成。

use alloc::vec::Vec;
use rcmg_geometry::Capsule;

use super::mesh::{add, frame, length, push_pole, push_ring, scale, sub};
use super::{CapsuleMesh, CapsuleMeshError, CapsuleMeshLimits};
/// 将解析胶囊体转换为三角网格。
///
/// 零长度轴合法，此时输出球体网格。半球纬线按圆弧长度布置 UV 的 V 坐标，
/// 圆柱段按轴长布置；U 在接缝处复制顶点以免跨接缝插值。
pub fn tessellate_capsule(
    capsule: &Capsule,
    radial_segments: usize,
    hemisphere_segments: usize,
    limits: CapsuleMeshLimits,
) -> Result<CapsuleMesh, CapsuleMeshError> {
    let point_a = [capsule.point_a.x, capsule.point_a.y, capsule.point_a.z];
    let point_b = [capsule.point_b.x, capsule.point_b.y, capsule.point_b.z];
    if point_a
        .into_iter()
        .chain(point_b)
        .any(|value| !value.is_finite())
        || !capsule.radius.is_finite()
        || capsule.radius <= 0.0
    {
        return Err(CapsuleMeshError::InvalidCapsule);
    }
    if radial_segments < 3
        || radial_segments > limits.max_radial_segments
        || hemisphere_segments == 0
        || hemisphere_segments > limits.max_hemisphere_segments
    {
        return Err(CapsuleMeshError::InvalidTessellation);
    }

    let axis = sub(point_b, point_a);
    let axis_length = length(axis);
    let is_sphere = axis_length == 0.0;
    let axis = if is_sphere {
        [0.0, 1.0, 0.0]
    } else {
        scale(axis, (1.0 / axis_length) as f32)
    };
    let (u_axis, v_axis) = frame(axis);
    let ring_count = if is_sphere {
        hemisphere_segments
            .checked_mul(2)
            .and_then(|value| value.checked_sub(1))
    } else {
        hemisphere_segments.checked_mul(2)
    }
    .ok_or(CapsuleMeshError::OutputLimit)?;
    let ring_width = radial_segments
        .checked_add(1)
        .ok_or(CapsuleMeshError::OutputLimit)?;
    let vertex_count = ring_count
        .checked_mul(ring_width)
        .and_then(|value| value.checked_add(radial_segments.checked_mul(2)?))
        .ok_or(CapsuleMeshError::OutputLimit)?;
    let triangle_count = ring_count
        .checked_mul(radial_segments)
        .and_then(|value| value.checked_mul(2))
        .ok_or(CapsuleMeshError::OutputLimit)?;
    if vertex_count > limits.max_vertices
        || triangle_count > limits.max_triangles
        || vertex_count > u32::MAX as usize
    {
        return Err(CapsuleMeshError::OutputLimit);
    }

    let radius = f64::from(capsule.radius);
    let total_arc = core::f64::consts::PI * radius + if is_sphere { 0.0 } else { axis_length };
    let mut vertices = Vec::new();
    vertices
        .try_reserve_exact(vertex_count)
        .map_err(|_| CapsuleMeshError::Allocation)?;
    let mut triangles = Vec::new();
    triangles
        .try_reserve_exact(triangle_count)
        .map_err(|_| CapsuleMeshError::Allocation)?;
    let bottom_pole = push_pole(
        &mut vertices,
        add(point_a, scale(axis, -capsule.radius)),
        scale(axis, -1.0),
        radial_segments,
        false,
    )?;

    let step = core::f64::consts::FRAC_PI_2 / hemisphere_segments as f64;
    let mut rings = Vec::new();
    rings
        .try_reserve_exact(ring_count)
        .map_err(|_| CapsuleMeshError::Allocation)?;
    for segment in 1..=hemisphere_segments {
        let theta = -core::f64::consts::FRAC_PI_2 + step * segment as f64;
        let arc = radius * (theta + core::f64::consts::FRAC_PI_2);
        rings.push(push_ring(
            &mut vertices,
            point_a,
            axis,
            u_axis,
            v_axis,
            radius,
            theta,
            arc / total_arc,
            radial_segments,
        )?);
    }
    if !is_sphere {
        rings.push(push_ring(
            &mut vertices,
            point_b,
            axis,
            u_axis,
            v_axis,
            radius,
            0.0,
            (core::f64::consts::FRAC_PI_2 * radius + axis_length) / total_arc,
            radial_segments,
        )?);
    }
    for segment in 1..hemisphere_segments {
        let theta = step * segment as f64;
        let arc = core::f64::consts::FRAC_PI_2 * radius
            + if is_sphere { 0.0 } else { axis_length }
            + radius * theta;
        rings.push(push_ring(
            &mut vertices,
            point_b,
            axis,
            u_axis,
            v_axis,
            radius,
            theta,
            arc / total_arc,
            radial_segments,
        )?);
    }
    let top_pole = push_pole(
        &mut vertices,
        add(point_b, scale(axis, capsule.radius)),
        axis,
        radial_segments,
        true,
    )?;

    for segment in 0..radial_segments {
        triangles.push([
            bottom_pole + segment as u32,
            rings[0] + (segment + 1) as u32,
            rings[0] + segment as u32,
        ]);
    }
    for pair in rings.windows(2) {
        let lower = pair[0];
        let upper = pair[1];
        for segment in 0..radial_segments {
            let lower_a = lower + segment as u32;
            let lower_b = lower_a + 1;
            let upper_a = upper + segment as u32;
            let upper_b = upper_a + 1;
            triangles.push([lower_a, lower_b, upper_a]);
            triangles.push([lower_b, upper_b, upper_a]);
        }
    }
    let upper_ring = *rings.last().ok_or(CapsuleMeshError::OutputLimit)?;
    for segment in 0..radial_segments {
        triangles.push([
            upper_ring + segment as u32,
            upper_ring + (segment + 1) as u32,
            top_pole + segment as u32,
        ]);
    }
    if vertices.len() != vertex_count || triangles.len() != triangle_count {
        return Err(CapsuleMeshError::OutputLimit);
    }
    Ok(CapsuleMesh {
        vertices,
        triangles,
    })
}
