//! 路径阵列只组合原站位与四元数内核；局部+X为种子前进轴，最小转角定姿态。
use super::{PathPatternParams, PatternError};
use alloc::vec::Vec;
use rcmg_core::{Quat, XYZ, reduction::norm};
use rcmg_curve::{PolylinePath, PolylinePathLimits, PolylineVertexSide};

/// 沿米制折线均匀放置顶点；align_to_path将种子局部+X轴对齐当前入段切向。
pub fn path_pattern(
    vertices: &[XYZ<f32>],
    params: &PathPatternParams,
) -> Result<Vec<XYZ<f32>>, PatternError> {
    if vertices.is_empty() || vertices.iter().any(|v| !finite(*v)) {
        return Err(PatternError::InvalidGeometry);
    }
    if params.count == 0 {
        return Err(PatternError::InvalidParams);
    }
    if params.path.len() < 2 {
        return Err(PatternError::InsufficientPathPoints);
    }
    let path = PolylinePath::borrowed(
        &params.path,
        0.,
        PolylinePathLimits {
            max_points: params.path.len(),
            max_output_samples: 0,
        },
    )
    .map_err(|_| PatternError::InvalidParams)?;
    let count = params
        .count
        .checked_mul(vertices.len())
        .ok_or(PatternError::InvalidParams)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| PatternError::InvalidParams)?;
    for index in 0..params.count {
        let fraction = if params.count == 1 {
            0.
        } else {
            (index as f64 / (params.count - 1) as f64) as f32
        };
        let sample = path
            .sample_with_side(
                path.total_length_m() * fraction,
                PolylineVertexSide::Incoming,
            )
            .map_err(|_| PatternError::InvalidParams)?;
        let rotation = if params.align_to_path {
            align_x(sample.tangent)
        } else {
            Quat::IDENTITY
        };
        for vertex in vertices {
            let point = rotation.mul_vec3(*vertex) + sample.position_m;
            if !finite(point) {
                return Err(PatternError::InvalidGeometry);
            }
            result.push(point);
        }
    }
    Ok(result)
}

fn finite(v: XYZ<f32>) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

fn align_x(tangent: XYZ<f32>) -> Quat<f32> {
    let axis = XYZ::new(1., 0., 0.).cross(tangent);
    let length = norm([axis.x, axis.y, axis.z].into_iter());
    if length > 0. {
        Quat::from_axis_angle(
            axis / length,
            rcmg_traits::DifferentiableScalar::atan2(length, tangent.x),
        )
    } else if tangent.x < 0. {
        Quat::from_rotation_y(core::f32::consts::PI)
    } else {
        Quat::IDENTITY
    }
}
