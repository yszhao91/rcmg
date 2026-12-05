//! 原焊接的顶点替换计划、局部误差及一次提交；没有第二套身份模型。
use super::*;

pub(super) fn add_vertex_replacement(
    replacements: &mut Vec<(VertexId, VertexId)>,
    topology: &BRepTopology,
    source: VertexId,
    target: VertexId,
    tolerance: f32,
) -> Result<(), ExactIntersectionWeldError> {
    if let Some(existing_index) = replacements.iter().position(|item| item.0 == source) {
        let existing_target = replacements[existing_index].1;
        if existing_target != target {
            let existing_vertex = topology
                .vertices
                .get(existing_target.0)
                .ok_or(ExactIntersectionWeldError::ConflictingVertexMap(source))?;
            let candidate_vertex = topology
                .vertices
                .get(target.0)
                .ok_or(ExactIntersectionWeldError::ConflictingVertexMap(source))?;
            let allowed_distance = accumulated_tolerance_budget(
                existing_vertex.tolerance.max(candidate_vertex.tolerance),
                tolerance,
                existing_vertex.point,
                candidate_vertex.point,
            )
            .ok_or(ExactIntersectionWeldError::InvalidInput)?;
            if existing_vertex.point.distance(candidate_vertex.point) > allowed_distance {
                return Err(ExactIntersectionWeldError::ConflictingVertexMap(source));
            }

            // 同一图交点可能锚定到几何重合、但尚未拓扑合并的边界顶点。
            // 这里只规范工具顶点的替换目标，不改写目标操作数自身的拓扑结构。
            let canonical = if target.0 < existing_target.0 {
                target
            } else {
                existing_target
            };
            let alias = if canonical == target {
                existing_target
            } else {
                target
            };
            for replacement in replacements.iter_mut() {
                if replacement.1 == alias {
                    replacement.1 = canonical;
                }
            }
            if let Some(alias_replacement) = replacements
                .iter()
                .find(|replacement| replacement.0 == alias)
            {
                if alias_replacement.1 != canonical {
                    return Err(ExactIntersectionWeldError::ConflictingVertexMap(alias));
                }
            } else {
                // 两个目标顶点由同一交线图节点证明等价，记录目标侧别名归一，
                // 使既有微小伪边能够在后续拓扑检查中显式坍缩。
                replacements.push((alias, canonical));
            }
        }
    } else {
        replacements.push((source, target));
    }
    Ok(())
}

pub(super) fn apply_vertex_replacements(
    topology: &mut BRepTopology,
    replacements: &[(VertexId, VertexId)],
    tolerance: f32,
) -> Result<(), ExactIntersectionWeldError> {
    for edge_index in 0..topology.edges.len() {
        let source_start = topology.edges[edge_index].start_vertex;
        let source_end = topology.edges[edge_index].end_vertex;
        let target_start = replacement_target(replacements, source_start);
        let target_end = replacement_target(replacements, source_end);
        let collapses = source_start != source_end && target_start == target_end;
        if collapses {
            let start = &topology.vertices[source_start.0];
            let end = &topology.vertices[source_end.0];
            let target = &topology.vertices[target_start.0];
            let budget = accumulated_tolerance_budget(
                start.tolerance.max(end.tolerance).max(target.tolerance),
                tolerance,
                start.point,
                end.point,
            )
            .ok_or(ExactIntersectionWeldError::InvalidInput)?;
            let residual = start.point.distance(end.point);
            if residual > budget {
                return Err(ExactIntersectionWeldError::InvalidVertexCollapse {
                    edge: EdgeId(edge_index),
                    source_start,
                    source_end,
                    target: target_start,
                    residual_bits: residual.to_bits(),
                    tolerance_bits: budget.to_bits(),
                });
            }
        }
        let edge = &mut topology.edges[edge_index];
        edge.start_vertex = target_start;
        edge.end_vertex = target_end;
        edge.degenerate |= collapses;
    }
    for (source, target) in replacements {
        let source_point = topology.vertices[source.0].point;
        let source_tolerance = topology.vertices[source.0].tolerance;
        let target_vertex = &mut topology.vertices[target.0];
        let merge_residual = (target_vertex.point - source_point).length();
        target_vertex.tolerance = target_vertex
            .tolerance
            .max(source_tolerance)
            .max(merge_residual);
    }
    Ok(())
}

pub(super) fn replacement_target(
    replacements: &[(VertexId, VertexId)],
    source: VertexId,
) -> VertexId {
    replacements
        .iter()
        .find_map(|item| (item.0 == source).then_some(item.1))
        .unwrap_or(source)
}
