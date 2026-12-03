//! NURBS作者结构、有限正权重与原生域唯一验证。
use super::NurbsSurfaceDifferentialError;
use crate::NurbsSurface;
use alloc::vec::Vec;
use rcmg_core::XYZ;

pub(crate) fn validate(
    surface: &NurbsSurface,
    u: f32,
    v: f32,
) -> Result<(usize, usize), NurbsSurfaceDifferentialError> {
    let u_count = surface.control_points.len();
    let v_count = surface.control_points.first().map(Vec::len).unwrap_or(0);
    if u_count <= surface.u_degree
        || v_count <= surface.v_degree
        || surface
            .control_points
            .iter()
            .any(|row| row.len() != v_count)
        || surface.weights.len() != u_count
        || surface.weights.iter().any(|row| row.len() != v_count)
        || surface.u_knots.len() != u_count + surface.u_degree + 1
        || surface.v_knots.len() != v_count + surface.v_degree + 1
        || surface.u_knots.windows(2).any(|pair| pair[0] > pair[1])
        || surface.v_knots.windows(2).any(|pair| pair[0] > pair[1])
    {
        return Err(NurbsSurfaceDifferentialError::InvalidLayout);
    }
    if !u.is_finite()
        || !v.is_finite()
        || surface
            .control_points
            .iter()
            .flatten()
            .any(|point| !finite(*point))
        || surface
            .weights
            .iter()
            .flatten()
            .any(|weight| !weight.is_finite() || *weight <= 0.0)
        || surface
            .u_knots
            .iter()
            .chain(&surface.v_knots)
            .any(|value| !value.is_finite())
    {
        return Err(NurbsSurfaceDifferentialError::NonFiniteData);
    }
    let u_domain = (surface.u_knots[surface.u_degree], surface.u_knots[u_count]);
    let v_domain = (surface.v_knots[surface.v_degree], surface.v_knots[v_count]);
    if u_domain.0 >= u_domain.1 || v_domain.0 >= v_domain.1 {
        return Err(NurbsSurfaceDifferentialError::InvalidLayout);
    }
    if u < u_domain.0 || u > u_domain.1 || v < v_domain.0 || v > v_domain.1 {
        return Err(NurbsSurfaceDifferentialError::ParameterOutOfDomain);
    }
    Ok((u_count, v_count))
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
