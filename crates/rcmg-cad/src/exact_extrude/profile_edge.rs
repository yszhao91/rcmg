//! 原支撑端点残差和全域NURBS锚定；本次机械迁移不改预算/范围。
use super::ExactProfileEdge;
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_topo::{CurveGeometry, evaluate_curve};
/// 把轮廓声明端点落实到支撑曲线，避免拓扑环闭合但 p-curve 环保留裂缝。
pub(super) fn normalized_profile_edge(
    edge: &ExactProfileEdge,
    tolerance: f32,
) -> Result<ExactProfileEdge, &'static str> {
    let evaluated_start = evaluate_curve(&edge.curve, edge.parameter_range.0);
    let evaluated_end = evaluate_curve(&edge.curve, edge.parameter_range.1);
    let scale = endpoint_scale(&[edge.start, edge.end, evaluated_start, evaluated_end]);
    let budget = tolerance.max(scale * f32::EPSILON * 16.0);
    if (evaluated_start - edge.start).length() > budget
        || (evaluated_end - edge.end).length() > budget
    {
        return Err("精确轮廓端点与支撑曲线超出容差");
    }
    let curve = match &edge.curve {
        CurveGeometry::Line { .. } => {
            let span = edge.parameter_range.1 - edge.parameter_range.0;
            let direction = (edge.end - edge.start) / span;
            let start = edge.start - direction * edge.parameter_range.0;
            CurveGeometry::Line {
                start,
                end: start + direction,
            }
        }
        CurveGeometry::Nurbs(curve) => anchor_full_nurbs(curve, edge),
        curve => curve.clone(),
    };
    Ok(ExactProfileEdge {
        source_name: edge.source_name.clone(),
        start: edge.start,
        end: edge.end,
        curve,
        parameter_range: edge.parameter_range,
    })
}

fn anchor_full_nurbs(curve: &NurbsCurve<f32>, edge: &ExactProfileEdge) -> CurveGeometry {
    let mut points = curve.control_points().to_vec();
    let knots = curve.knots();
    let degree = curve.degree();
    let domain = (knots[degree], knots[points.len()]);
    let parameter_scale = domain
        .0
        .abs()
        .max(domain.1.abs())
        .max(edge.parameter_range.0.abs())
        .max(edge.parameter_range.1.abs())
        .max(1.0);
    let parameter_tolerance = parameter_scale * f32::EPSILON * 8.0;
    let forward = (edge.parameter_range.0 - domain.0).abs() <= parameter_tolerance
        && (edge.parameter_range.1 - domain.1).abs() <= parameter_tolerance;
    let reversed = (edge.parameter_range.0 - domain.1).abs() <= parameter_tolerance
        && (edge.parameter_range.1 - domain.0).abs() <= parameter_tolerance;
    if forward {
        points[0] = edge.start;
        *points.last_mut().expect("有效 NURBS 必须包含控制点") = edge.end;
    } else if reversed {
        *points.last_mut().expect("有效 NURBS 必须包含控制点") = edge.start;
        points[0] = edge.end;
    } else {
        return CurveGeometry::Nurbs(curve.clone());
    }
    CurveGeometry::Nurbs(NurbsCurve::new(
        points,
        curve.weights().to_vec(),
        knots.to_vec(),
        degree,
    ))
}

fn endpoint_scale(points: &[XYZ<f32>]) -> f32 {
    points.iter().fold(1.0_f32, |scale, point| {
        scale
            .max(point.x.abs())
            .max(point.y.abs())
            .max(point.z.abs())
    })
}
