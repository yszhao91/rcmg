//! 已验证Line的端口投影；不重算原native参数或以曲线舍入误差移动作者Vertex。
use super::*;

pub(super) fn sample<E>(
    brep: &BRepTopology,
    occurrence: &OrientedEdge,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<XYZ<f32>>, TessellationWorkError<E>> {
    work::charge(work, None, 1)?;
    let edge = brep
        .get_edge(occurrence.edge_id)
        .ok_or(TessellationError::InvalidTopology("严格边界引用的边不存在"))?;
    let CurveGeometry::Line { start, end } = edge.curve else {
        return Err(TessellationError::InvalidTopology("严格存储端点边界仅接受Line").into());
    };
    let finite = |p: XYZ<f32>| [p.x, p.y, p.z].into_iter().all(f32::is_finite);
    if !finite(start)
        || !finite(end)
        || start == end
        || !edge.parameter_range.0.is_finite()
        || !edge.parameter_range.1.is_finite()
        || edge.parameter_range.0 == edge.parameter_range.1
        || edge.start_vertex == edge.end_vertex
        || edge.degenerate
    {
        return Err(TessellationError::InvalidTopology("严格Line支撑/原生域退化或非有限").into());
    }
    work::charge(work, None, 1)?;
    let first = brep
        .vertices
        .get(edge.start_vertex.0)
        .ok_or(TessellationError::InvalidTopology("严格边界起点不存在"))?
        .point;
    work::charge(work, None, 1)?;
    let last = brep
        .vertices
        .get(edge.end_vertex.0)
        .ok_or(TessellationError::InvalidTopology("严格边界终点不存在"))?
        .point;
    if !finite(first) || !finite(last) || first == last {
        return Err(TessellationError::InvalidTopology("严格Line真实端点退化或非有限").into());
    }
    work::charge(work, None, 1)?;
    Ok(if occurrence.orientation == EdgeOrientation::Reversed {
        vec![last, first]
    } else {
        vec![first, last]
    })
}
