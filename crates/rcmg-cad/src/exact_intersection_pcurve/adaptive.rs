//! 参数域自适应细分及原四分之一近似预算；不承载端点重写或曲线识别。
use super::project;
use crate::{
    IntersectionMaterializeError, IntersectionMaterializeOptions,
    exact_intersection_trim::FaceParameterization,
    exact_parameter_geometry::{point_segment_distance2, unwrap_periodic_near},
};
use alloc::vec::Vec;
use rcmg_topo::CurveGeometry;

#[derive(Debug, Clone, Copy)]
pub(super) struct ProjectionSubdivisionContext<'a> {
    pub(super) curve: &'a CurveGeometry,
    pub(super) surface: FaceParameterization<'a>,
    pub(super) options: IntersectionMaterializeOptions,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ProjectionInterval {
    pub(super) start: f32,
    pub(super) end: f32,
    pub(super) start_uv: [f32; 2],
    pub(super) end_uv: [f32; 2],
    pub(super) depth: u8,
}

pub(super) fn project_subdivide(
    context: ProjectionSubdivisionContext<'_>,
    interval: ProjectionInterval,
    parameters: &mut Vec<f32>,
    points: &mut Vec<[f32; 2]>,
) -> Result<(), IntersectionMaterializeError> {
    let ProjectionSubdivisionContext {
        curve,
        surface,
        options,
    } = context;
    let ProjectionInterval {
        start,
        end,
        start_uv,
        end_uv,
        depth,
    } = interval;
    let middle = (start + end) * 0.5;
    let mut middle_uv = project(curve, middle, surface, options)?;
    middle_uv[0] = unwrap_periodic_near(
        middle_uv[0],
        (start_uv[0] + end_uv[0]) * 0.5,
        surface.u_period(),
    );
    if point_segment_distance2(middle_uv, start_uv, end_uv) <= approximation_tolerance(options) {
        parameters.push(end);
        points.push(end_uv);
        return Ok(());
    }
    if depth >= options.max_depth {
        return Err(IntersectionMaterializeError::SubdivisionLimit);
    }
    project_subdivide(
        context,
        ProjectionInterval {
            start,
            end: middle,
            start_uv,
            end_uv: middle_uv,
            depth: depth + 1,
        },
        parameters,
        points,
    )?;
    project_subdivide(
        context,
        ProjectionInterval {
            start: middle,
            end,
            start_uv: middle_uv,
            end_uv,
            depth: depth + 1,
        },
        parameters,
        points,
    )
}

/// p-curve 离散只消费四分之一参数预算，余量保留给投影残差、端点锚定和边界认证。
pub(super) fn approximation_tolerance(options: IntersectionMaterializeOptions) -> f32 {
    options.parameter_tolerance * 0.25
}
