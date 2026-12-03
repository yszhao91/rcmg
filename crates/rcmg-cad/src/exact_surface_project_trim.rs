//! 世界空间闭合区域到解析曲面参数域的投影裁剪。

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId};

use crate::{
    exact_surface_inverse::{ExactSurfaceInverseOptions, project_point_to_face},
    exact_surface_parameter::{ExactAnalyticSurface, ExactSurfaceParameterFace},
    exact_surface_trim::{
        ExactSurfaceTrimMode, ExactSurfaceTrimOptions, ExactSurfaceTrimRegion,
        ExactSurfaceTrimResult, trim_face_by_regions,
    },
};

/// 一个世界空间裁剪区域。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactWorldTrimRegion {
    /// 区域的外环。
    pub outer: Vec<XYZ<f32>>,
    /// 区域的内环集合。
    pub holes: Vec<Vec<XYZ<f32>>>,
}

/// 解析面投影参数。
#[derive(Debug, Clone, Copy)]
pub struct ExactSurfaceProjectionOptions {
    /// 逆参数计算的几何容差。
    pub tolerance: f32,
    /// 允许的最大投影距离；`None` 表示不限制。
    pub maximum_distance: Option<f32>,
    /// 数值逆参数 Provider 的最大迭代数。
    pub maximum_iterations: u32,
}

/// 世界区域投影裁剪失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceProjectTrimError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 引用的面不存在。
    MissingFace,
    /// 三维裁剪区域无效。
    InvalidWorldRegion,
    /// 边界向目标曲面投影失败。
    ProjectionFailed,
    /// 投影距离超过允许容差。
    ProjectionDistanceExceeded,
    /// 曲面裁剪失败。
    TrimFailed,
}

impl core::fmt::Display for ExactSurfaceProjectTrimError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "草图投影裁剪输入无效",
            Self::MissingFace => "草图投影裁剪目标面不存在",
            Self::InvalidWorldRegion => "世界空间裁剪区域退化或包含非有限点",
            Self::ProjectionFailed => "世界空间区域无法投影到目标曲面参数域",
            Self::ProjectionDistanceExceeded => "区域到目标曲面的投影距离超过上限",
            Self::TrimFailed => "投影区域未能生成有效曲面裁剪",
        })
    }
}

/// 将世界空间区域正交投影到解析面，再调用统一 pcurve 裁剪 Provider。
pub fn project_regions_and_trim_face(
    source_name: &str,
    source: &BRepTopology,
    face_id: FaceId,
    mode: ExactSurfaceTrimMode,
    regions: &[ExactWorldTrimRegion],
    projection: ExactSurfaceProjectionOptions,
    trim: ExactSurfaceTrimOptions,
) -> Result<ExactSurfaceTrimResult, ExactSurfaceProjectTrimError> {
    if source_name.trim().is_empty()
        || regions.is_empty()
        || !projection.tolerance.is_finite()
        || projection.tolerance <= 0.0
        || projection
            .maximum_distance
            .is_some_and(|value| !value.is_finite() || value < 0.0)
    {
        return Err(ExactSurfaceProjectTrimError::InvalidInput);
    }
    let face = source
        .get_face(face_id)
        .ok_or(ExactSurfaceProjectTrimError::MissingFace)?;
    let analytic = ExactAnalyticSurface::from_geometry(&face.surface);
    let mut projected = Vec::with_capacity(regions.len());
    for region in regions {
        if !valid_loop(&region.outer) || region.holes.iter().any(|hole| !valid_loop(hole)) {
            return Err(ExactSurfaceProjectTrimError::InvalidWorldRegion);
        }
        projected.push(if let Some(surface) = analytic {
            let parameter = ExactSurfaceParameterFace::from_world_loops(
                surface,
                &region.outer,
                &region.holes,
                projection.tolerance,
            )
            .map_err(|_| ExactSurfaceProjectTrimError::ProjectionFailed)?;
            validate_distance(
                surface,
                &region.outer,
                &parameter.outer,
                projection.maximum_distance,
            )?;
            for (world, uv) in region.holes.iter().zip(&parameter.holes) {
                validate_distance(surface, world, uv, projection.maximum_distance)?;
            }
            ExactSurfaceTrimRegion {
                outer: parameter.outer,
                holes: parameter.holes,
            }
        } else {
            ExactSurfaceTrimRegion {
                outer: project_loop_numerically(source, face_id, &region.outer, projection)?,
                holes: region
                    .holes
                    .iter()
                    .map(|hole| project_loop_numerically(source, face_id, hole, projection))
                    .collect::<Result<Vec<_>, _>>()?,
            }
        });
    }
    trim_face_by_regions(source_name, source, face_id, mode, &projected, trim)
        .map_err(|_| ExactSurfaceProjectTrimError::TrimFailed)
}

fn project_loop_numerically(
    source: &BRepTopology,
    face_id: FaceId,
    world: &[XYZ<f32>],
    projection: ExactSurfaceProjectionOptions,
) -> Result<Vec<[f32; 2]>, ExactSurfaceProjectTrimError> {
    let mut result = Vec::with_capacity(world.len());
    for point in world {
        let projected = project_point_to_face(
            source,
            face_id,
            *point,
            result.last().copied(),
            ExactSurfaceInverseOptions {
                spatial_tolerance: projection.tolerance,
                parameter_tolerance: (projection.tolerance * 1.0e-2).max(1.0e-8),
                maximum_iterations: projection.maximum_iterations,
                seed_grid_size: 5,
            },
        )
        .map_err(|_| ExactSurfaceProjectTrimError::ProjectionFailed)?;
        if projection
            .maximum_distance
            .is_some_and(|maximum| projected.distance > maximum)
        {
            return Err(ExactSurfaceProjectTrimError::ProjectionDistanceExceeded);
        }
        result.push(projected.uv);
    }
    Ok(result)
}

fn validate_distance(
    surface: ExactAnalyticSurface,
    world: &[XYZ<f32>],
    parameters: &[[f32; 2]],
    maximum: Option<f32>,
) -> Result<(), ExactSurfaceProjectTrimError> {
    let Some(maximum) = maximum else {
        return Ok(());
    };
    if world
        .iter()
        .zip(parameters)
        .any(|(point, uv)| (surface.evaluate(*uv) - *point).length() > maximum)
    {
        Err(ExactSurfaceProjectTrimError::ProjectionDistanceExceeded)
    } else {
        Ok(())
    }
}

fn valid_loop(points: &[XYZ<f32>]) -> bool {
    points.len() >= 3
        && points
            .iter()
            .all(|point| point.x.is_finite() && point.y.is_finite() && point.z.is_finite())
}
