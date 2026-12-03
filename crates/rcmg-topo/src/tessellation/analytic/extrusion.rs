//! 固定向量拉伸的矩形域薄适配：母线采样仅复用原curve所有者。

extern crate alloc;
use alloc::vec::Vec;

use super::super::{curve, offset};
use super::{TessellationError, TessellationOptions, XYZ, push_triangle};
use crate::CurveGeometry;

pub(super) fn rectangular_strip(
    profile: &CurveGeometry,
    direction: XYZ<f32>,
    u_range: (f32, f32),
    v_range: (f32, f32),
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    // 维持旧解析网格的min(12)深度界限；原采样器按非零节点跨度检查。
    // 深度现在作用于每个母线跨度，不再强迫全参数域使用同一均匀步长。
    let points = curve::sample_curve(
        profile,
        u_range,
        TessellationOptions {
            max_curve_depth: options.max_curve_depth.min(12),
            ..options
        },
    )?;
    Ok(strip_points(&points, direction, v_range))
}

/// 同一已证矩形保留原UV节点；逐原span调用唯一曲线采样核，避免盖/壁原生分段失配。
pub(super) fn segmented_strip(
    profile: &CurveGeometry,
    direction: XYZ<f32>,
    boundary: &[[f32; 2]],
    ranges: ((f32, f32), (f32, f32)),
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    let mut parameters = boundary.iter().map(|point| point[0]).collect::<Vec<_>>();
    parameters.sort_by(f32::total_cmp);
    parameters.dedup();
    let mut output = Vec::new();
    for span in parameters.windows(2) {
        output.extend(rectangular_strip(
            profile,
            direction,
            (span[0], span[1]),
            ranges.1,
            options,
        )?);
    }
    Ok(output)
}

/// 普通与分段矩形共用原平行四边形装配正文，不另写曲面离散算法。
fn strip_points(
    points: &[XYZ<f32>],
    direction: XYZ<f32>,
    v_range: (f32, f32),
) -> Vec<[XYZ<f32>; 3]> {
    let mut output = Vec::with_capacity(points.len().saturating_sub(1) * 2);
    for pair in points.windows(2) {
        // S(u,v)=C(u)+direction*v；母线弦与固定方向形成平行四边形，
        // v没有曲率或uv混合项。此合同不认证world f32绝对误差。
        let corners = [
            offset::extrusion_point(pair[0], direction, v_range.0),
            offset::extrusion_point(pair[1], direction, v_range.0),
            offset::extrusion_point(pair[1], direction, v_range.1),
            offset::extrusion_point(pair[0], direction, v_range.1),
        ];
        push_triangle(&mut output, [corners[0], corners[1], corners[2]]);
        push_triangle(&mut output, [corners[0], corners[2], corners[3]]);
    }
    output
}
