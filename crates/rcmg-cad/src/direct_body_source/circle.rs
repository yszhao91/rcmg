//! 精确圆面：4个解析裁剪段共享同一圆支撑，不持久化Sketch或多边形近似。
use super::{
    DirectBodySource, DirectBodySourceError as Error, PlanarCircleRequest, create, validate,
};
use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion};
use alloc::{format, string::String, vec, vec::Vec};
use rcmg_topo::{CurveGeometry, evaluate_curve};

/// 从空白原生平面建立精确圆面；只显式生成v3，不改变原Line创建合同。
pub fn create_planar_circle(
    request: PlanarCircleRequest,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodySource, Error> {
    let region = profile(&request)?;
    let topology = create::fill(&region, request.plane, request.tolerance)?;
    DirectBodySource::from_analytic_brep(&topology, request.tolerance, allocator)
}

fn profile(request: &PlanarCircleRequest) -> Result<ExactProfileRegion, Error> {
    validate::tolerance(request.tolerance)?;
    validate::plane(request.plane)?;
    if !request.radius.is_finite()
        || request.radius <= request.tolerance
        || request.center.iter().any(|x| !x.is_finite())
    {
        return Err(Error::InvalidTopology(
            "圆心/半径无效或半径未超过来源长度容差",
        ));
    }
    let origin = validate::xyz(request.plane.origin);
    let u = validate::xyz(request.plane.u_axis);
    let v = validate::xyz(request.plane.v_axis);
    let coordinates = crate::exact_planar_pcurve::PlanarCoordinates::try_from_axes(
        origin,
        u,
        v,
        request.tolerance,
    )
    .map_err(Error::PlanarCoordinates)?;
    let center = origin + u * request.center[0] + v * request.center[1];
    if [center.x, center.y, center.z]
        .iter()
        .any(|x| !x.is_finite())
    {
        return Err(Error::InvalidTopology("圆心世界坐标溢出"));
    }
    let curve = CurveGeometry::CircularArc {
        center,
        normal: coordinates.normal(),
        reference_direction: u,
        radius: request.radius,
        start_angle: 0.,
        end_angle: core::f32::consts::TAU,
    };
    let angles = [
        0.,
        core::f32::consts::FRAC_PI_2,
        core::f32::consts::PI,
        core::f32::consts::FRAC_PI_2 * 3.,
        core::f32::consts::TAU,
    ];
    let points = angles[..4]
        .iter()
        .map(|&t| evaluate_curve(&curve, t))
        .collect::<Vec<_>>();
    // 最后一个拓扑顶点与第一个是同一身份；曲线周期端点舍入仍由原完整残差门禁认证。
    let edges = (0..4)
        .map(|i| ExactProfileEdge {
            source_name: format!("circle/arc/{i}"),
            start: points[i],
            end: points[(i + 1) % 4],
            curve: curve.clone(),
            parameter_range: (angles[i], angles[i + 1]),
        })
        .collect();
    let outer = crate::exact_profile_orientation::canonical_loop(
        &ExactProfileLoop {
            source_name: "circle/outer".into(),
            edges,
        },
        true,
        origin,
        u,
        v,
        request.tolerance,
    )
    .map_err(Error::Kernel)?;
    Ok(ExactProfileRegion {
        source_name: "circle".into(),
        outer,
        holes: vec![],
    })
}

#[cfg(test)]
mod tests;
