//! 原生参数域上的离散质量统计；失败不跳过，不拿零平均曲率伪装平坦。
use super::{SurfaceAnalysis, SurfaceAnalysisError as Error, SurfaceQuality, frame::encode};
use crate::{NurbsSurface, NurbsSurfaceDifferentialError};

/// 每轴至少2点，总样本不超过一百万；此报告不是连续曲面极值保证。
/// 每点半径由最大绝对主曲率决定，平坦点以正无穷和显式计数表达。
pub fn evaluate_surface_quality(
    surface: &NurbsSurface,
    samples: usize,
) -> Result<SurfaceQuality, Error> {
    let count = samples
        .checked_mul(samples)
        .filter(|&n| samples >= 2 && n <= 1_000_000)
        .ok_or(Error::InvalidSampling)?;
    let u0 = *surface
        .u_knots
        .get(surface.u_degree)
        .ok_or(NurbsSurfaceDifferentialError::InvalidLayout)?;
    let v0 = *surface
        .v_knots
        .get(surface.v_degree)
        .ok_or(NurbsSurfaceDifferentialError::InvalidLayout)?;
    let (nu, nv) = crate::nurbs_differential::validate(surface, u0, v0)?;
    let u1 = surface.u_knots[nu];
    let v1 = surface.v_knots[nv];
    let mut min_radius = f64::INFINITY;
    let mut max_radius = 0.0_f64;
    let mut radius_sum = 0.0;
    let mut flat = 0;
    let mut mean = 0.0;
    let mut variance_sum = 0.0;
    let mut measured = 0;
    for i in 0..samples {
        let u = parameter(u0, u1, i, samples);
        for j in 0..samples {
            let v = parameter(v0, v1, j, samples);
            let curvature = surface.curvature(u, v)?;
            let largest = f64::from(curvature.k1.abs().max(curvature.k2.abs()));
            if largest == 0.0 {
                flat += 1;
            } else {
                let radius = 1.0 / largest;
                // 真实有限但不可表示的半径不能混入平坦无穷标记。
                encode(radius)?;
                min_radius = min_radius.min(radius);
                max_radius = max_radius.max(radius);
                radius_sum += radius;
            }
            measured += 1;
            let value = f64::from(curvature.mean);
            let delta = value - mean;
            mean += delta / measured as f64;
            variance_sum += delta * (value - mean);
        }
    }
    Ok(SurfaceQuality {
        min_radius: if flat == count {
            f32::INFINITY
        } else {
            encode(min_radius)?
        },
        max_radius: if flat > 0 {
            f32::INFINITY
        } else {
            encode(max_radius)?
        },
        avg_radius: if flat > 0 {
            f32::INFINITY
        } else {
            encode(radius_sum / count as f64)?
        },
        curvature_variation: encode((variance_sum.max(0.0) / count as f64).sqrt())?,
        sample_count: count,
        flat_sample_count: flat,
    })
}

fn parameter(start: f32, end: f32, index: usize, samples: usize) -> f32 {
    if index == samples - 1 {
        end
    } else {
        (f64::from(start)
            + (f64::from(end) - f64::from(start)) * index as f64 / (samples - 1) as f64)
            as f32
    }
}
