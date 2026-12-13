//! 跨平台接缝认证的显式诊断；不改变分类、原始pcurve或显示策略。
use super::*;

pub(super) fn rejected(
    topology: &BRepTopology,
    first: &BRepPCurve,
    second: &BRepPCurve,
    period: f32,
) {
    if std::env::var_os("RCMG_TRACE_PERIODIC_SEAM").is_none() {
        return;
    }
    let Some(edge) = topology.edges.get(first.edge_id.0) else {
        return;
    };
    let line = |p: &BRepPCurve| match &p.curve {
        ParametricCurve2D::Line { origin, direction } => Some((*origin, *direction)),
        _ => None,
    };
    eprintln!(
        "RCMG periodic seam rejected: edge={:?}; vertices={:?}; range={:?}; face={:?}; loop={:?}; period={period:?}; first=({:?},{:?},{:?}); second=({:?},{:?},{:?})",
        edge.id,
        (edge.start_vertex, edge.end_vertex),
        edge.parameter_range,
        first.face_id,
        first.loop_id,
        first.edge_index,
        first.parameter_range,
        line(first),
        second.edge_index,
        second.parameter_range,
        line(second)
    );
    let Some(ring) = topology.loops.get(first.loop_id.0) else {
        return;
    };
    for (index, occurrence) in ring.edges.iter().enumerate().take(32) {
        let Some(boundary) = topology.edges.get(occurrence.edge_id.0) else {
            continue;
        };
        if matches!(
            boundary.curve,
            CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. }
        ) {
            eprintln!(
                "RCMG periodic ring: occurrence={index}; edge={boundary:?}; pcurve_line={:?}",
                topology
                    .pcurve(first.face_id, first.loop_id, index)
                    .and_then(line)
            );
        }
    }
}
