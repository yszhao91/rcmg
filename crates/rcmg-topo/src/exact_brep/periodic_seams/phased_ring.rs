//! 非零相位的f32整圈：只认原生闭圆边与两条缝pcurve共同的参数端点，不用几何容差猜缝。
use super::{BRepPCurve, BRepTopology, CurveGeometry, ParametricCurve2D};
use crate::{FaceId, LoopId};
use alloc::collections::BTreeMap;

type Curves<'a> = BTreeMap<(FaceId, LoopId, usize), Option<&'a BRepPCurve>>;

pub(super) fn certifies(
    topology: &BRepTopology,
    curves: &Curves<'_>,
    first: &BRepPCurve,
    second: &BRepPCurve,
    period: f32,
) -> bool {
    let (ParametricCurve2D::Line { origin: a, .. }, ParametricCurve2D::Line { origin: b, .. }) =
        (&first.curve, &second.curve)
    else {
        return false;
    };
    let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
    // 与原布尔对齐/完整圆构造相同的一次f32加法。仅此条件不够：TAU+minsub也会吞掉偏移。
    if lo >= hi || lo + period != hi {
        return false;
    }
    let seam = &topology.edges[first.edge_id.0];
    let ring = &topology.loops[first.loop_id.0];
    ring.edges.iter().enumerate().any(|(index, occurrence)| {
        let Some(edge) = topology.edges.get(occurrence.edge_id.0) else {
            return false;
        };
        let (start_angle, end_angle, radius) = match &edge.curve {
            CurveGeometry::Arc {
                start_angle,
                end_angle,
                radius,
                ..
            }
            | CurveGeometry::CircularArc {
                start_angle,
                end_angle,
                radius,
                ..
            } => (*start_angle, *end_angle, *radius),
            _ => return false,
        };
        if edge.degenerate
            || edge.start_vertex != edge.end_vertex
            || ![seam.start_vertex, seam.end_vertex].contains(&edge.start_vertex)
            || !radius.is_finite()
            || radius <= 0.
            || start_angle != lo
            || end_angle != hi
            || edge.parameter_range != (lo, hi)
        {
            return false;
        }
        let Some(Some(row)) = curves.get(&(first.face_id, first.loop_id, index)) else {
            return false;
        };
        // 该闭圆必须真的横跨两条缝，不能拿别处的闭圆、过期pcurve或近点替代身份。
        row.edge_id == edge.id
            && row.parameter_range == edge.parameter_range
            && matches!(&row.curve, ParametricCurve2D::Line { origin, direction }
                if origin[0] == 0. && origin[1].is_finite() && *direction == [1., 0.])
    })
}
