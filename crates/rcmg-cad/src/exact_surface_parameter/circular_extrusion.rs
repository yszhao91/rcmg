//! 圆母线拉伸的唯一原生参数投影；v保留完整拉伸向量对应的0..1语义。
use super::*;
use rcmg_core::SignedScalar;

pub(crate) fn project_circular_extrusion<T: FloatScalar + SignedScalar>(
    center: XYZ<T>,
    normal: XYZ<T>,
    reference_direction: XYZ<T>,
    direction: XYZ<T>,
    point: XYZ<T>,
    tolerance: T,
) -> Result<([T; 2], XYZ<T>), ExactSurfaceParameterError> {
    let axis = valid_axis(normal, tolerance)?;
    let reference = reference_direction - axis * dot(reference_direction, axis);
    if magnitude(reference) <= tolerance {
        return Err(ExactSurfaceParameterError::DegenerateAxis);
    }
    let reference = normalized(reference);
    let tangent = cross(axis, reference);
    let delta = point - center;
    let denominator = dot(direction, direction);
    if denominator <= tolerance * tolerance {
        return Err(ExactSurfaceParameterError::DegenerateAxis);
    }
    let v = dot(delta, direction) / denominator;
    let radial = delta - direction * v;
    if magnitude(radial) <= tolerance {
        return Err(ExactSurfaceParameterError::ParameterSingularity);
    }
    let u = dot(radial, tangent).atan2(dot(radial, reference));
    let normal = normalized(radial) * dot(axis, direction).signum();
    Ok(([u, v], normal))
}
