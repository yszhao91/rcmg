//! 原参数顺序和共同点残差检查；不得将它描述为求交证书生成器。
use super::{add, vector};
use crate::edge_split::spacing::EdgeSplitSpacingPolicy;
use crate::edge_split::types::*;
use crate::{BRepTopology, CurveGeometry, EdgeId, VertexId};
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};

pub(super) struct Cut {
    pub parameter: f32,
    pub vertex: VertexId,
    pub point: XYZ<f32>,
}

pub(super) fn ordered<S: EdgeSplitSpacingPolicy>(
    topology: &BRepTopology,
    edge: EdgeId,
    points: &[EdgeSplitVertexPoint],
    new_points: &[XYZ<f32>],
    used: &mut [bool],
    tolerance: f32,
) -> Result<Vec<Cut>, EdgeSplitBatchError> {
    let source = topology
        .edges
        .get(edge.0)
        .ok_or(EdgeSplitError::InvalidEdge)?;
    // 策略只消费已获证的原Line；不是将任意曲线的容差改零。
    if S::CERTIFIED_LINE && !matches!(&source.curve, CurveGeometry::Line { .. }) {
        return Err(EdgeSplitError::InvalidSplitPoint.into());
    }
    let spacing = if S::CERTIFIED_LINE { 0. } else { tolerance };
    let stored_ends = if S::CERTIFIED_LINE {
        let ends = [source.start_vertex, source.end_vertex]
            .map(|id| topology.vertices.get(id.0).map(|vertex| vertex.point));
        let first = ends[0].ok_or(EdgeSplitBatchError::InvalidVertex)?;
        let last = ends[1].ok_or(EdgeSplitBatchError::InvalidVertex)?;
        // 原Line本身的存储端点也须可分；不同ID或evaluated端点不能替代实际点。
        if source.start_vertex == source.end_vertex
            || !finite(first)
            || !finite(last)
            || distance(first, last, 0.)? != PointDistanceRelation::Outside
        {
            return Err(EdgeSplitError::DegenerateRange.into());
        }
        Some(ends)
    } else {
        None
    };
    let range = source.parameter_range;
    let span = range.1 - range.0;
    let first = crate::evaluate_curve(&source.curve, range.0);
    let last = crate::evaluate_curve(&source.curve, range.1);
    if !span.is_finite()
        || same_parameter(range.0, range.1)
        || !finite(first)
        || !finite(last)
        || (source.start_vertex != source.end_vertex
            && distance(first, last, spacing)? != PointDistanceRelation::Outside)
    {
        return Err(EdgeSplitError::DegenerateRange.into());
    }
    let mut result = vector(points.len())?;
    for point in points {
        let (vertex, position, residual_limit) = match point.vertex {
            EdgeSplitVertex::Existing(id) => {
                let vertex = topology
                    .vertices
                    .get(id.0)
                    .ok_or(EdgeSplitBatchError::InvalidVertex)?;
                if !vertex.tolerance.is_finite() || vertex.tolerance < 0.0 {
                    return Err(EdgeSplitBatchError::InvalidVertex);
                }
                (id, vertex.point, tolerance.min(vertex.tolerance))
            }
            EdgeSplitVertex::New(slot) => {
                let position = *new_points
                    .get(slot)
                    .ok_or(EdgeSplitBatchError::InvalidVertex)?;
                used[slot] = true;
                (
                    VertexId(add(topology.vertices.len(), slot)?),
                    position,
                    tolerance,
                )
            }
        };
        let fraction = (point.parameter - range.0) / span;
        let evaluated = crate::evaluate_curve(&source.curve, point.parameter);
        if !point.parameter.is_finite()
            || !fraction.is_finite()
            || !finite(position)
            || !finite(evaluated)
            || fraction <= 0.0
            || fraction >= 1.0
            || distance(evaluated, first, spacing)? != PointDistanceRelation::Outside
            || distance(evaluated, last, spacing)? != PointDistanceRelation::Outside
            || distance(evaluated, position, residual_limit)? != PointDistanceRelation::Within
        {
            return Err(EdgeSplitError::InvalidSplitPoint.into());
        }
        if let Some(ends) = stored_ends {
            // 残差预算可能包含端点；实际存储点也须非零，不能仅凭不同ID或求值点。
            if vertex == source.start_vertex || vertex == source.end_vertex {
                return Err(EdgeSplitError::InvalidSplitPoint.into());
            }
            for end in ends {
                let end = end.ok_or(EdgeSplitBatchError::InvalidVertex)?;
                if !finite(end) || distance(position, end, 0.)? != PointDistanceRelation::Outside {
                    return Err(EdgeSplitError::InvalidSplitPoint.into());
                }
            }
        }
        result.push(Cut {
            parameter: point.parameter,
            vertex,
            point: position,
        });
    }
    // fraction可能在宽原生域中舍入相同；保序只按原parameter及原域方向。
    result.sort_by(|a, b| {
        if range.0 < range.1 {
            a.parameter.total_cmp(&b.parameter)
        } else {
            b.parameter.total_cmp(&a.parameter)
        }
    });
    for pair in result.windows(2) {
        if pair[0].parameter.to_bits() == pair[1].parameter.to_bits()
            || pair[0].vertex == pair[1].vertex
            || distance(pair[1].point, pair[0].point, spacing)? != PointDistanceRelation::Outside
        {
            return Err(EdgeSplitError::DuplicateParameter.into());
        }
    }
    Ok(result)
}

fn distance(
    first: XYZ<f32>,
    second: XYZ<f32>,
    limit: f32,
) -> Result<PointDistanceRelation, EdgeSplitBatchError> {
    match classify_point_distance_f32(first, second, limit) {
        Ok(PointDistanceRelation::Uncertain) | Err(_) => {
            Err(EdgeSplitBatchError::UncertainDistance)
        }
        Ok(relation) => Ok(relation),
    }
}

fn same_parameter(first: f32, second: f32) -> bool {
    fn bits(value: f32) -> u32 {
        let bits = value.to_bits();
        if bits & 0x8000_0000 == 0 {
            bits | 0x8000_0000
        } else {
            !bits
        }
    }
    bits(first).abs_diff(bits(second)) <= 2
}

pub(super) fn finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
