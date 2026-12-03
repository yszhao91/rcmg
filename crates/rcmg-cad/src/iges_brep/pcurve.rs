//! IGES Type 508 权威参数曲线到 B-Rep pcurve 的转换。

use alloc::format;
use alloc::vec::Vec;

use rcmg_core::Result;
use rcmg_topo::{BRepPCurve, FaceId, LoopId, ParametricCurve2D};

use crate::iges::{IgesConicArc, IgesEntity, IgesFile, IgesTransformation};

use super::{IgesBrepBuilder, parse_error};

impl IgesBrepBuilder<'_> {
    pub(super) fn attach_face_pcurves(
        &mut self,
        face_id: FaceId,
        loops: &[(i32, LoopId)],
    ) -> Result<bool> {
        let mut sources = Vec::new();
        for (reference, loop_id) in loops {
            let Some(IgesEntity::Loop { uses, .. }) = self.file.get_entity(*reference) else {
                return Err(parse_error(format!("IGES D{reference} 不是 Type 508 环")));
            };
            sources.push((*loop_id, uses.clone()));
        }
        let counts = sources.iter().flat_map(|(_, uses)| uses.iter().map(|item| item.pcurves.len()))
            .collect::<Vec<_>>();
        if counts.iter().all(|count| *count == 0) { return Ok(false) }
        if counts.iter().any(|count| *count != 1) {
            return Err(parse_error("IGES 面的 Type 508 pcurve 必须完整且每次边使用恰好一条"));
        }
        for (loop_id, uses) in sources {
            let occurrences = self.topology.loops[loop_id.0].edges.clone();
            if uses.len() != occurrences.len() {
                return Err(parse_error("IGES pcurve 数量与环边数量不一致"));
            }
            for (edge_index, (source, occurrence)) in uses.iter().zip(occurrences).enumerate() {
                let edge = &self.topology.edges[occurrence.edge_id.0];
                let curve = pcurve_from_entity(self.file, source.pcurves[0].curve, edge.parameter_range)?;
                self.topology.add_pcurve(BRepPCurve {
                    face_id, loop_id, edge_index, edge_id: occurrence.edge_id,
                    curve, parameter_range: edge.parameter_range,
                });
            }
        }
        Ok(true)
    }
}

fn pcurve_from_entity(
    file: &IgesFile,
    reference: i32,
    range: (f32, f32),
) -> Result<ParametricCurve2D> {
    let transform = uv_transform(file, reference)?;
    match file.get_entity(reference) {
        Some(IgesEntity::Line { start, end, .. }) => {
            let start = uv_point(transform, [start.x, start.y]);
            let end = uv_point(transform, [end.x, end.y]);
            let delta = range.1 - range.0;
            if delta.abs() <= 1.0e-12 { return Err(parse_error("IGES 直线 pcurve 参数范围退化")) }
            let direction = [(end[0] - start[0]) / delta, (end[1] - start[1]) / delta];
            Ok(ParametricCurve2D::Line {
                origin: [start[0] - direction[0] * range.0, start[1] - direction[1] * range.0],
                direction,
            })
        }
        Some(IgesEntity::CircularArc { center, start, .. }) => {
            let radius = ((start.x - center.x).powi(2) + (start.y - center.y).powi(2)).sqrt();
            if radius <= 1.0e-12 { return Err(parse_error("IGES 圆 pcurve 半径退化")) }
            Ok(ParametricCurve2D::EllipseArc {
                center: uv_point(transform, [center.x, center.y]),
                axis_u: uv_vector(transform, [radius, 0.0]),
                axis_v: uv_vector(transform, [0.0, radius]),
            })
        }
        Some(IgesEntity::ConicArc(value)) => transform_curve(ellipse(value, range)?, transform),
        Some(IgesEntity::NurbsCurve { degree, control_points, weights, knots, .. }) => Ok(
            ParametricCurve2D::Nurbs {
                degree: usize::try_from(*degree).map_err(|_| parse_error("IGES pcurve 次数无效"))?,
                control_points: control_points.iter()
                    .map(|point| uv_point(transform, [point.x, point.y])).collect(),
                weights: weights.clone(), knots: knots.clone(),
            },
        ),
        _ => Err(parse_error(format!("IGES Type 508 引用了不支持的 pcurve D{reference}"))),
    }
}

fn ellipse(value: &IgesConicArc, range: (f32, f32)) -> Result<ParametricCurve2D> {
    let [a, b, c, d, e, f] = value.coefficients;
    let q01 = b * 0.5;
    let determinant = a * c - q01 * q01;
    if determinant <= 1.0e-16 { return Err(parse_error("IGES Type 104 不是非退化椭圆")) }
    let center = [
        -(c * d - q01 * e) / (2.0 * determinant),
        -(-q01 * d + a * e) / (2.0 * determinant),
    ];
    let rhs = -(a * center[0] * center[0] + b * center[0] * center[1]
        + c * center[1] * center[1] + d * center[0] + e * center[1] + f);
    if rhs <= 1.0e-16 { return Err(parse_error("IGES Type 104 椭圆右端项无效")) }
    let s00 = a / rhs; let s01 = q01 / rhs; let s11 = c / rhs;
    let discriminant = ((s00 - s11) * (s00 - s11) + 4.0 * s01 * s01).sqrt();
    let first_value = (s00 + s11 - discriminant) * 0.5;
    let second_value = (s00 + s11 + discriminant) * 0.5;
    if first_value <= 0.0 || second_value <= 0.0 {
        return Err(parse_error("IGES Type 104 椭圆特征值无效"));
    }
    let first_direction = if s01.abs() > 1.0e-8 {
        normalize([s01, first_value - s00])?
    } else if s00 <= s11 { [1.0, 0.0] } else { [0.0, 1.0] };
    let second_direction = [-first_direction[1], first_direction[0]];
    let u = [first_direction[0] / first_value.sqrt(), first_direction[1] / first_value.sqrt()];
    let v = [second_direction[0] / second_value.sqrt(), second_direction[1] / second_value.sqrt()];
    let candidates = [
        (u, v), (negate(u), v), (u, negate(v)), (negate(u), negate(v)),
        (v, u), (negate(v), u), (v, negate(u)), (negate(v), negate(u)),
    ];
    let (axis_u, axis_v) = candidates.into_iter().min_by(|left, right| {
        score(center, left.0, left.1, range, value).total_cmp(
            &score(center, right.0, right.1, range, value))
    }).ok_or_else(|| parse_error("IGES Type 104 椭圆轴恢复失败"))?;
    let mismatch = score(center, axis_u, axis_v, range, value);
    let scale = length(axis_u).max(length(axis_v)).max(1.0);
    if mismatch > scale * 2.0e-4 {
        return Err(parse_error(format!("IGES Type 104 椭圆端点与参数范围不一致: {mismatch}")));
    }
    Ok(ParametricCurve2D::EllipseArc { center, axis_u, axis_v })
}

fn uv_transform(file: &IgesFile, reference: i32) -> Result<IgesTransformation> {
    let transform = file.entity_transformation(reference)?;
    if transform.linear[2][0].abs() > 1.0e-7 || transform.linear[2][1].abs() > 1.0e-7 {
        return Err(parse_error(format!(
            "IGES pcurve D{reference} 的 Type 124 变换把参数曲线带出 UV 平面"
        )));
    }
    Ok(transform)
}

fn transform_curve(
    curve: ParametricCurve2D,
    transform: IgesTransformation,
) -> Result<ParametricCurve2D> {
    match curve {
        ParametricCurve2D::EllipseArc { center, axis_u, axis_v } => Ok(
            ParametricCurve2D::EllipseArc {
                center: uv_point(transform, center),
                axis_u: uv_vector(transform, axis_u),
                axis_v: uv_vector(transform, axis_v),
            },
        ),
        _ => Err(parse_error("IGES Type 104 恢复结果不是椭圆")),
    }
}

fn uv_point(transform: IgesTransformation, point: [f32; 2]) -> [f32; 2] {
    [
        transform.linear[0][0] * point[0] + transform.linear[0][1] * point[1]
            + transform.translation.x,
        transform.linear[1][0] * point[0] + transform.linear[1][1] * point[1]
            + transform.translation.y,
    ]
}

fn uv_vector(transform: IgesTransformation, vector: [f32; 2]) -> [f32; 2] {
    [
        transform.linear[0][0] * vector[0] + transform.linear[0][1] * vector[1],
        transform.linear[1][0] * vector[0] + transform.linear[1][1] * vector[1],
    ]
}

fn score(
    center: [f32; 2], u: [f32; 2], v: [f32; 2], range: (f32, f32), value: &IgesConicArc,
) -> f32 {
    let first = evaluate_ellipse(center, u, v, range.0);
    let last = evaluate_ellipse(center, u, v, range.1);
    distance(first, [value.start.x, value.start.y]) + distance(last, [value.end.x, value.end.y])
}

fn evaluate_ellipse(center: [f32; 2], u: [f32; 2], v: [f32; 2], parameter: f32) -> [f32; 2] {
    [center[0] + u[0] * parameter.cos() + v[0] * parameter.sin(),
        center[1] + u[1] * parameter.cos() + v[1] * parameter.sin()]
}

fn normalize(value: [f32; 2]) -> Result<[f32; 2]> {
    let magnitude = length(value);
    if magnitude <= 1.0e-12 { return Err(parse_error("IGES Type 104 椭圆轴退化")) }
    Ok([value[0] / magnitude, value[1] / magnitude])
}

fn negate(value: [f32; 2]) -> [f32; 2] { [-value[0], -value[1]] }
fn length(value: [f32; 2]) -> f32 { (value[0] * value[0] + value[1] * value[1]).sqrt() }
fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}
