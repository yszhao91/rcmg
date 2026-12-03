//! 原图级整圈缝对齐正文；不改变既有角度选择和输入源。
use crate::{
    ExactAnalyticSurface, ExactIntersectionCurve3, ExactIntersectionGraph, IntersectionOperand,
    exact_intersection_curve_brep::brep_curve,
};
use rcmg_topo::{BRepTopology, CurveGeometry};
/// 对完整圆交线重定参数起点，保持几何不变，并让两个操作数共享同一个缝边节点。
pub(crate) fn align_circular_seams(
    graph: &mut ExactIntersectionGraph,
    target: &BRepTopology,
    tool: &BRepTopology,
) {
    for edge in &mut graph.edges {
        let ExactIntersectionCurve3::Circle(circle) = edge.curve else {
            continue;
        };
        if edge.start != edge.end
            || (edge.parameter_range.1 - edge.parameter_range.0).abs()
                < core::f32::consts::TAU - graph.tolerance
        {
            continue;
        }
        for face_ref in [edge.first_face, edge.second_face] {
            let topology = match face_ref.operand {
                IntersectionOperand::Target => target,
                IntersectionOperand::Tool(_) => tool,
            };
            let face = &topology.faces[face_ref.face_id.0];
            let Some(ExactAnalyticSurface::Cylinder(cylinder)) =
                ExactAnalyticSurface::from_geometry(&face.surface)
            else {
                continue;
            };
            if cylinder.axis.normalize().cross(circle.normal).length() > graph.tolerance {
                continue;
            }
            let boundary = &topology.loops[face.outer_loop.0].edges;
            let seam = boundary.iter().find(|item| {
                boundary
                    .iter()
                    .filter(|other| other.edge_id == item.edge_id)
                    .count()
                    == 2
                    && matches!(
                        topology.edges[item.edge_id.0].curve,
                        CurveGeometry::Line { .. }
                    )
            });
            let Some(seam) = seam else { continue };
            let CurveGeometry::Line {
                start: seam_start,
                end: seam_end,
            } = &topology.edges[seam.edge_id.0].curve
            else {
                continue;
            };
            let seam_direction = *seam_end - *seam_start;
            let denominator = seam_direction.dot(circle.normal);
            if denominator.abs() <= graph.tolerance {
                continue;
            }
            let point = *seam_start
                + seam_direction * ((circle.center - *seam_start).dot(circle.normal) / denominator);
            let Ok((curve, _)) = brep_curve(&edge.curve, (0.0, core::f32::consts::TAU)) else {
                continue;
            };
            let CurveGeometry::CircularArc {
                center,
                normal,
                reference_direction,
                ..
            } = curve
            else {
                continue;
            };
            let first = reference_direction.normalize();
            let second = normal.normalize().cross(first).normalize();
            let radial = point - center;
            let angle = radial.dot(second).atan2(radial.dot(first));
            let curve_point = center
                + first * (circle.radius * angle.cos())
                + second * (circle.radius * angle.sin());
            edge.parameter_range = (angle, angle + core::f32::consts::TAU);
            graph.nodes[edge.start.0].point = curve_point;
            break;
        }
    }
}
