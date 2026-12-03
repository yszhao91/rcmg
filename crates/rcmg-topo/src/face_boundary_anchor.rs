//! 面边界点的权威边定位与事务式顶点插入。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;

use crate::{
    BRepTopology, EdgeId, EdgeProjection, EdgeProjectionError, EdgeProjectionLocation,
    EdgeProjectionOptions, EdgeSplitError, EdgeSplitPoint, FaceId, LoopId, VertexId,
    evaluate_curve, project_point_to_brep_edge, split_brep_edge, split_brep_edge_in_place,
};

/// 一个点在面边界中的稳定定位结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceBoundaryLocation {
    /// 所属边界环。
    pub loop_id: LoopId,
    /// 环中的边出现索引。
    pub edge_index: usize,
    /// 权威三维边。
    pub edge_id: EdgeId,
    /// 边原生参数。
    pub parameter: f32,
    /// 曲线上的投影点。
    pub point: XYZ<f32>,
    /// 三维投影残差。
    pub distance: f32,
    /// 已有端点或边内部。
    pub location: EdgeProjectionLocation,
}

/// 边界锚定后可供交线复用的顶点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnchoredBoundaryPoint {
    /// 锚定前定位信息。
    pub boundary: FaceBoundaryLocation,
    /// 已有或新插入的拓扑顶点。
    pub vertex_id: VertexId,
    /// 顶点的权威曲线位置。
    pub point: XYZ<f32>,
}

/// 面边界定位或锚定错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceBoundaryAnchorError {
    /// 面或边界环引用失效。
    InvalidTopology,
    /// 单边投影失败。
    EdgeProjection(EdgeProjectionError),
    /// 全部边界边都无法执行投影；保留首个失败边和失败总数用于恢复诊断。
    NoUsableBoundaryEdge {
        /// 按环顺序遇到的首个失败边。
        first_edge: EdgeId,
        /// 首个失败边的投影错误。
        first_error: EdgeProjectionError,
        /// 无法执行投影的边界边总数。
        failed_edges: usize,
    },
    /// 点不在任何面边界边的容差带内。
    NotOnBoundary,
    /// 点同时命中多个不共享同一顶点的边界位置。
    AmbiguousBoundary,
    /// 锚定点触发的边分裂失败。
    EdgeSplit(EdgeSplitError),
}

impl fmt::Display for FaceBoundaryAnchorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTopology => formatter.write_str("面边界锚定拓扑引用失效"),
            Self::EdgeProjection(error) => write!(formatter, "面边界边投影失败: {error}"),
            Self::NoUsableBoundaryEdge {
                first_edge,
                first_error,
                failed_edges,
            } => write!(
                formatter,
                "面边界没有可投影边: 首个失败边 {first_edge:?}, 错误 {first_error}, 失败边数 {failed_edges}"
            ),
            Self::NotOnBoundary => formatter.write_str("锚定点不位于面边界容差带内"),
            Self::AmbiguousBoundary => formatter.write_str("锚定点对应多个不相容的边界位置"),
            Self::EdgeSplit(error) => write!(formatter, "面边界锚定边分裂失败: {error}"),
        }
    }
}

/// 只读定位一个点在指定面外环或孔环上的权威边参数。
pub fn locate_face_boundary_point(
    topology: &BRepTopology,
    face_id: FaceId,
    point: XYZ<f32>,
    options: EdgeProjectionOptions,
) -> Result<FaceBoundaryLocation, FaceBoundaryAnchorError> {
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(FaceBoundaryAnchorError::InvalidTopology)?;
    let mut loops = Vec::with_capacity(1 + face.inner_loops.len());
    loops.push(face.outer_loop);
    loops.extend_from_slice(&face.inner_loops);
    let mut matches = Vec::new();
    let mut projection_successes = 0_usize;
    let mut projection_failures = Vec::new();
    for loop_id in loops {
        let loop_item = topology
            .loops
            .get(loop_id.0)
            .ok_or(FaceBoundaryAnchorError::InvalidTopology)?;
        for (edge_index, occurrence) in loop_item.edges.iter().enumerate() {
            let projection =
                match project_point_to_brep_edge(topology, occurrence.edge_id, point, options) {
                    Ok(projection) => {
                        projection_successes += 1;
                        projection
                    }
                    Err(error) => {
                        projection_failures.push((occurrence.edge_id, error));
                        continue;
                    }
                };
            if projection.distance <= options.geometric_tolerance {
                matches.push(location(loop_id, edge_index, projection));
            }
        }
    }
    if matches.is_empty() {
        if projection_successes == 0 {
            let (first_edge, first_error) = projection_failures
                .first()
                .copied()
                .ok_or(FaceBoundaryAnchorError::InvalidTopology)?;
            return Err(FaceBoundaryAnchorError::NoUsableBoundaryEdge {
                first_edge,
                first_error,
                failed_edges: projection_failures.len(),
            });
        }
        return Err(FaceBoundaryAnchorError::NotOnBoundary);
    }
    matches.sort_by(|first, second| first.distance.total_cmp(&second.distance));
    let tie_tolerance = residual_tie_tolerance(point, options.geometric_tolerance);
    let best_distance = matches[0].distance;
    let nearest_count = matches
        .iter()
        .take_while(|location| location.distance <= best_distance + tie_tolerance)
        .count();
    let nearest = &matches[..nearest_count];
    // 周期面的同一条缝边会以两个方向出现，不是两个不相容的几何位置。
    let same_edge = nearest.iter().all(|location| {
        location.edge_id == nearest[0].edge_id
            && (location.parameter - nearest[0].parameter).abs() <= options.parameter_tolerance
    });
    if nearest.len() > 1
        && !same_boundary_vertex(nearest)
        && !same_geometric_boundary_vertex(nearest, options.geometric_tolerance)
        && !same_certified_boundary_vertex(topology, nearest, options.geometric_tolerance)
        && !same_edge
        && !same_smooth_boundary_location(topology, nearest, options)
    {
        return Err(FaceBoundaryAnchorError::AmbiguousBoundary);
    }
    Ok(nearest[0])
}

/// 定位面边界点；若命中边内部，则事务式分裂共享边并返回新顶点。
pub fn anchor_face_boundary_point(
    topology: &mut BRepTopology,
    face_id: FaceId,
    point: XYZ<f32>,
    options: EdgeProjectionOptions,
) -> Result<AnchoredBoundaryPoint, FaceBoundaryAnchorError> {
    anchor_face_boundary_point_impl(topology, face_id, point, options, false)
}

/// 在调用方已持有可回滚事务副本时锚定边界点。
pub fn anchor_face_boundary_point_in_place(
    topology: &mut BRepTopology,
    face_id: FaceId,
    point: XYZ<f32>,
    options: EdgeProjectionOptions,
) -> Result<AnchoredBoundaryPoint, FaceBoundaryAnchorError> {
    anchor_face_boundary_point_impl(topology, face_id, point, options, true)
}

fn anchor_face_boundary_point_impl(
    topology: &mut BRepTopology,
    face_id: FaceId,
    point: XYZ<f32>,
    options: EdgeProjectionOptions,
    defer_topology_validation: bool,
) -> Result<AnchoredBoundaryPoint, FaceBoundaryAnchorError> {
    let boundary = locate_face_boundary_point(topology, face_id, point, options)?;
    let vertex_id = match boundary.location {
        EdgeProjectionLocation::StartVertex(vertex_id)
        | EdgeProjectionLocation::EndVertex(vertex_id) => vertex_id,
        EdgeProjectionLocation::Interior => {
            let points = [EdgeSplitPoint {
                parameter: boundary.parameter,
                point: boundary.point,
            }];
            let result = if defer_topology_validation {
                split_brep_edge_in_place(
                    topology,
                    boundary.edge_id,
                    &points,
                    options.geometric_tolerance,
                )
            } else {
                split_brep_edge(
                    topology,
                    boundary.edge_id,
                    &points,
                    options.geometric_tolerance,
                )
            }
            .map_err(FaceBoundaryAnchorError::EdgeSplit)?;
            *result
                .vertices
                .first()
                .ok_or(FaceBoundaryAnchorError::InvalidTopology)?
        }
    };
    let vertex = topology
        .vertices
        .get_mut(vertex_id.0)
        .ok_or(FaceBoundaryAnchorError::InvalidTopology)?;
    let point = vertex.point;
    // 边界曲线位置是权威几何；输入点只是一份数值交线近似。把二者残差写入
    // 顶点公差证书，使后续共享边、交线边和面分裂使用同一个拓扑顶点。
    vertex.tolerance = vertex
        .tolerance
        .max(options.geometric_tolerance)
        .max((point - boundary.point).length())
        .max(boundary.distance);
    Ok(AnchoredBoundaryPoint {
        boundary,
        vertex_id,
        point,
    })
}

fn location(
    loop_id: LoopId,
    edge_index: usize,
    projection: EdgeProjection,
) -> FaceBoundaryLocation {
    FaceBoundaryLocation {
        loop_id,
        edge_index,
        edge_id: projection.edge_id,
        parameter: projection.parameter,
        point: projection.point,
        distance: projection.distance,
        location: projection.location,
    }
}

fn same_boundary_vertex(locations: &[FaceBoundaryLocation]) -> bool {
    let vertex = match locations[0].location {
        EdgeProjectionLocation::StartVertex(value) | EdgeProjectionLocation::EndVertex(value) => {
            value
        }
        EdgeProjectionLocation::Interior => return false,
    };
    locations.iter().all(|location| match location.location {
        EdgeProjectionLocation::StartVertex(value) | EdgeProjectionLocation::EndVertex(value) => {
            value == vertex
        }
        EdgeProjectionLocation::Interior => false,
    })
}

fn same_geometric_boundary_vertex(locations: &[FaceBoundaryLocation], tolerance: f32) -> bool {
    locations.iter().all(|location| {
        !matches!(location.location, EdgeProjectionLocation::Interior)
            && (location.point - locations[0].point).length() <= tolerance
    })
}

/// 使用端点自身的累计误差证书识别数值上分离、拓扑上同一的分片角点。
fn same_certified_boundary_vertex(
    topology: &BRepTopology,
    locations: &[FaceBoundaryLocation],
    operation_tolerance: f32,
) -> bool {
    let Some(reference) = certified_endpoint(topology, locations[0], operation_tolerance) else {
        return false;
    };
    locations.iter().all(|location| {
        certified_endpoint(topology, *location, operation_tolerance).is_some_and(|candidate| {
            let budget = local_tolerance_budget(
                reference.1.max(candidate.1),
                operation_tolerance,
                reference.0,
                candidate.0,
            );
            (candidate.0 - reference.0).length() <= budget
        })
    })
}

fn certified_endpoint(
    topology: &BRepTopology,
    location: FaceBoundaryLocation,
    operation_tolerance: f32,
) -> Option<(XYZ<f32>, f32)> {
    let edge = topology.edges.get(location.edge_id.0)?;
    [edge.start_vertex, edge.end_vertex]
        .into_iter()
        .filter_map(|vertex_id| {
            let vertex = topology.vertices.get(vertex_id.0)?;
            let residual = (location.point - vertex.point).length();
            let budget = local_tolerance_budget(
                vertex.tolerance,
                operation_tolerance,
                location.point,
                vertex.point,
            );
            (residual <= budget).then_some((vertex.point, vertex.tolerance, residual))
        })
        .min_by(|first, second| first.2.total_cmp(&second.2))
        .map(|(point, tolerance, _)| (point, tolerance))
}

fn local_tolerance_budget(
    inherited_tolerance: f32,
    operation_tolerance: f32,
    first: XYZ<f32>,
    second: XYZ<f32>,
) -> f32 {
    let coordinate_scale = first
        .x
        .abs()
        .max(first.y.abs())
        .max(first.z.abs())
        .max(second.x.abs())
        .max(second.y.abs())
        .max(second.z.abs())
        .max(1.0);
    inherited_tolerance.max(0.0) + operation_tolerance + coordinate_scale * f32::EPSILON * 8.0
}

/// 分片后的不同拓扑边可以在同一光滑边界位置重叠；这类命中代表同一个锚点。
/// 真正的边界交叉具有不平行切向，仍必须由调用方显式消歧。
fn same_smooth_boundary_location(
    topology: &BRepTopology,
    locations: &[FaceBoundaryLocation],
    options: EdgeProjectionOptions,
) -> bool {
    let Some(reference) = boundary_tangent(topology, locations[0], options.parameter_tolerance)
    else {
        return false;
    };
    locations.iter().all(|location| {
        (location.point - locations[0].point).length() <= options.geometric_tolerance
            && boundary_tangent(topology, *location, options.parameter_tolerance)
                .is_some_and(|tangent| tangent.dot(reference).abs() >= 1.0 - 1.0e-4)
    })
}

fn boundary_tangent(
    topology: &BRepTopology,
    location: FaceBoundaryLocation,
    parameter_tolerance: f32,
) -> Option<XYZ<f32>> {
    let edge = topology.edges.get(location.edge_id.0)?;
    let minimum = edge.parameter_range.0.min(edge.parameter_range.1);
    let maximum = edge.parameter_range.0.max(edge.parameter_range.1);
    let span = maximum - minimum;
    if !span.is_finite() || span <= parameter_tolerance {
        return None;
    }
    let step = (span * 1.0e-3)
        .max(parameter_tolerance * 4.0)
        .min(span * 0.25);
    let before = (location.parameter - step).clamp(minimum, maximum);
    let after = (location.parameter + step).clamp(minimum, maximum);
    let tangent = evaluate_curve(&edge.curve, after) - evaluate_curve(&edge.curve, before);
    let length = tangent.length();
    (length.is_finite() && length > 0.0).then_some(tangent / length)
}

fn residual_tie_tolerance(point: XYZ<f32>, geometric_tolerance: f32) -> f32 {
    let coordinate_scale = point.x.abs().max(point.y.abs()).max(point.z.abs()).max(1.0);
    (geometric_tolerance * 1.0e-3)
        .max(f32::EPSILON * coordinate_scale * 8.0)
        .min(geometric_tolerance * 0.25)
}

#[cfg(test)]
mod tests;
