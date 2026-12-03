//! 已获证完整Line/Plane工作域的给定存储闭边界方向；不冒充真实有理面积报告。
use super::*;
use crate::exact_planar_pcurve::PlanarCoordinates;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};

pub(super) fn sign(
    edges: &[ExactProfileEdge],
    origin: XYZ<f32>,
    u: XYZ<f32>,
    v: XYZ<f32>,
    tolerance: f32,
) -> Result<i8, &'static str> {
    if edges.len() < 3 {
        return Err("严格Line轮廓边数不足");
    }
    let frame = PlanarCoordinates::try_from_axes(origin, u, v, tolerance)
        .map_err(|_| "严格Line轮廓参数框无效")?;
    let mut points = Vec::with_capacity(edges.len());
    for (at, edge) in edges.iter().enumerate() {
        let rcmg_topo::CurveGeometry::Line { start, end } = edge.curve else {
            return Err("严格Line轮廓包含非Line支撑");
        };
        for (a, b) in [(start, end), (edge.start, edge.end)] {
            if !matches!(
                classify_point_distance_f32(a, b, 0.),
                Ok(PointDistanceRelation::Outside)
            ) {
                return Err("严格Line轮廓端点或支撑退化/非有限");
            }
        }
        if edge.end != edges[(at + 1) % edges.len()].start {
            return Err("严格Line轮廓存储端口未真实闭合");
        }
        points.push(
            frame
                .project_point(edge.start)
                .map_err(|_| "严格Line轮廓离面或不可表示")?,
        );
    }
    let sign = rcmg_geometry::oriented_line_area_exact_f32(
        (0..points.len()).map(|at| (points[at], points[(at + 1) % points.len()])),
    )
    .map_err(|_| "严格Line轮廓面积方向无法认证")?
    .sign();
    if sign == 0 {
        Err("严格Line轮廓面积为零")
    } else {
        Ok(sign)
    }
}
