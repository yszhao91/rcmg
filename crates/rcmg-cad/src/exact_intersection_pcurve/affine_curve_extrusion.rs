//! 拉伸面生成线的解析 p-curve 投影。

use rcmg_core::XYZ;
use rcmg_topo::ParametricCurve2D;

use crate::exact_intersection_trim::FaceParameterization;

/// 对沿拉伸方向的仿射空间线生成固定 U、线性 V 的精确 p-curve。
///
/// 入口必须提供已确认保持原生参数仿射的空间线。函数使用一次反投影锁定
/// 母线参数，再以三维端点回代证书确认整条线属于同一条生成线；证书失败时
/// 返回 `None`，由调用方继续采用通用自适应投影。
pub(super) fn project_generator_line(
    endpoints: (XYZ<f32>, XYZ<f32>),
    range: (f32, f32),
    surface: FaceParameterization<'_>,
    surface_tolerance: f32,
) -> Option<ParametricCurve2D> {
    let direction = surface.curve_extrusion_direction()?;
    let direction_squared = direction.dot(direction);
    if !direction_squared.is_finite()
        || direction_squared <= certified_tolerance(direction, direction, surface_tolerance).powi(2)
        || !range.0.is_finite()
        || !range.1.is_finite()
        || range.0 == range.1
    {
        return None;
    }

    let (start, end) = endpoints;
    let anchor_tolerance = certified_tolerance(start, start, surface_tolerance);
    let anchor_uv = surface.project(start, anchor_tolerance).ok()?;
    if !anchor_uv[0].is_finite() {
        return None;
    }

    let base = surface.evaluate([anchor_uv[0], 0.0]);
    let start_uv = [anchor_uv[0], (start - base).dot(direction) / direction_squared];
    let end_uv = [anchor_uv[0], (end - base).dot(direction) / direction_squared];
    if !start_uv.into_iter().chain(end_uv).all(f32::is_finite) {
        return None;
    }

    let recovered_start = surface.evaluate(start_uv);
    let recovered_end = surface.evaluate(end_uv);
    if (recovered_start - start).length()
        > certified_tolerance(start, recovered_start, surface_tolerance)
        || (recovered_end - end).length()
            > certified_tolerance(end, recovered_end, surface_tolerance)
    {
        return None;
    }

    let inverse_span = 1.0 / (range.1 - range.0);
    let uv_direction = [0.0, (end_uv[1] - start_uv[1]) * inverse_span];
    Some(ParametricCurve2D::Line {
        origin: [
            start_uv[0],
            start_uv[1] - uv_direction[1] * range.0,
        ],
        direction: uv_direction,
    })
}

fn certified_tolerance(first: XYZ<f32>, second: XYZ<f32>, requested: f32) -> f32 {
    let coordinate_scale = first.length().max(second.length()).max(1.0);
    requested.max(coordinate_scale * f32::EPSILON * 16.0)
}
