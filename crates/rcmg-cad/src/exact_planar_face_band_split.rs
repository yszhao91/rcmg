//! 矩形平面侧面按边向起止间隙切出中间连接带。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, EdgeSplitPoint, FaceId, FaceSplitOccurrence, OrientedEdge,
    ParametricCurve2D, SurfaceGeometry, VertexId,
};

/// 平面连接带分裂结果。
#[derive(Debug, Clone)]
pub struct PlanarFaceBandSplit {
    /// 完成边和面分裂后的有效拓扑。
    pub topology: BRepTopology,
    /// 与局部工具连接面完整重合的中间面。
    pub connection_face: FaceId,
    /// 中间连接带在第一条边上的子边。
    pub connection_edge: EdgeId,
}

/// 平面连接带分裂错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarFaceBandSplitError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 指定面无效。
    InvalidFace,
    /// 曲面类型不受当前操作支持。
    UnsupportedSurface,
    /// 边界几何无法在容差内匹配。
    BoundaryMismatch,
    /// 切分带宽无效。
    InvalidGap,
    /// 边切分失败。
    EdgeSplit,
    /// 面切分失败。
    FaceSplit,
    /// 子形状演化跟踪失败。
    TrackingFailure,
}

impl fmt::Display for PlanarFaceBandSplitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidInput => "连接带分裂输入拓扑或容差无效",
            Self::InvalidFace => "连接带面或边引用无效",
            Self::UnsupportedSurface => "连接带只支持无孔平面侧面",
            Self::BoundaryMismatch => "连接带要求面上存在两条等长平行边",
            Self::InvalidGap => "连接带起止间隙无效或吃掉整条边",
            Self::EdgeSplit => "连接带边分裂失败",
            Self::FaceSplit => "连接带开放链面分裂失败",
            Self::TrackingFailure => "连接带分裂后无法追踪中间子面",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for PlanarFaceBandSplitError {}

/// 沿两条平行边同步分裂，并在平面侧面上切出中间连接带。
pub fn split_planar_face_band(
    source: &BRepTopology,
    face_id: FaceId,
    first_edge: EdgeId,
    second_edge: EdgeId,
    start_gap: f32,
    end_gap: f32,
    tolerance: f32,
) -> Result<PlanarFaceBandSplit, PlanarFaceBandSplitError> {
    if source.validate().is_err() || !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(PlanarFaceBandSplitError::InvalidInput);
    }
    let face = source
        .faces
        .get(face_id.0)
        .ok_or(PlanarFaceBandSplitError::InvalidFace)?;
    if !face.inner_loops.is_empty() || !matches!(&face.surface, SurfaceGeometry::Plane(_)) {
        return Err(PlanarFaceBandSplitError::UnsupportedSurface);
    }
    let boundary = &source
        .loops
        .get(face.outer_loop.0)
        .ok_or(PlanarFaceBandSplitError::InvalidFace)?
        .edges;
    if !boundary.iter().any(|item| item.edge_id == first_edge)
        || !boundary.iter().any(|item| item.edge_id == second_edge)
    {
        return Err(PlanarFaceBandSplitError::InvalidFace);
    }
    let first = edge_frame(source, first_edge)?;
    let second = edge_frame(source, second_edge)?;
    if (first.length - second.length).abs() > tolerance.max(first.length * 1.0e-4)
        || first.direction.dot(second.direction).abs() < 1.0 - 1.0e-4
    {
        return Err(PlanarFaceBandSplitError::BoundaryMismatch);
    }
    if !start_gap.is_finite()
        || !end_gap.is_finite()
        || start_gap < 0.0
        || end_gap < 0.0
        || start_gap + end_gap >= first.length - tolerance
    {
        return Err(PlanarFaceBandSplitError::InvalidGap);
    }
    let start_fraction = start_gap / first.length;
    let end_fraction = 1.0 - end_gap / first.length;
    if start_gap <= tolerance && end_gap <= tolerance {
        return Ok(PlanarFaceBandSplit {
            topology: source.clone(),
            connection_face: face_id,
            connection_edge: first_edge,
        });
    }

    let first_points = cut_points(&first, start_fraction, end_fraction, tolerance);
    let second_forward =
        (second.start - first.start).length() <= (second.end - first.start).length();
    let second_points = first_points
        .iter()
        .map(|point| {
            let fraction = native_fraction(&first, point.parameter);
            let mapped = if second_forward {
                fraction
            } else {
                1.0 - fraction
            };
            split_point(&second, mapped)
        })
        .collect::<Vec<_>>();
    let mut topology = source.clone();
    let first_split =
        rcmg_topo::split_brep_edge(&mut topology, first_edge, &first_points, tolerance)
            .map_err(|_| PlanarFaceBandSplitError::EdgeSplit)?;
    rcmg_topo::split_brep_edge(&mut topology, second_edge, &second_points, tolerance)
        .map_err(|_| PlanarFaceBandSplitError::EdgeSplit)?;
    let middle_fraction = (start_fraction + end_fraction) * 0.5;
    let middle_point = first.start + (first.end - first.start) * middle_fraction;
    let connection_edge = first_split
        .edges
        .iter()
        .copied()
        .find(|edge| point_on_edge(&topology, *edge, middle_point, tolerance))
        .ok_or(PlanarFaceBandSplitError::TrackingFailure)?;
    let mut connection_face = face_id;
    for fraction in [start_fraction, end_fraction] {
        if fraction <= tolerance || fraction >= 1.0 - tolerance {
            continue;
        }
        let first_point = first.start + (first.end - first.start) * fraction;
        let mapped = if second_forward {
            fraction
        } else {
            1.0 - fraction
        };
        let second_point = second.start + (second.end - second.start) * mapped;
        let first_vertex = find_vertex(&topology, first_point, tolerance)?;
        let second_vertex = find_vertex(&topology, second_point, tolerance)?;
        let separator = topology.add_edge(
            first_vertex,
            second_vertex,
            CurveGeometry::Line {
                start: first_point,
                end: second_point,
            },
            (0.0, 1.0),
        );
        let pcurve = planar_pcurve(&topology, connection_face, first_point, second_point)?;
        let split = rcmg_topo::split_brep_face_by_open_chain(
            &mut topology,
            connection_face,
            &[FaceSplitOccurrence {
                edge: OrientedEdge::forward(separator),
                pcurve,
                parameter_range: (0.0, 1.0),
            }],
            &[],
        )
        .map_err(|_| PlanarFaceBandSplitError::FaceSplit)?;
        connection_face = [split.first_face, split.second_face]
            .into_iter()
            .find(|candidate| face_contains_edge(&topology, *candidate, connection_edge))
            .ok_or(PlanarFaceBandSplitError::TrackingFailure)?;
    }
    Ok(PlanarFaceBandSplit {
        topology,
        connection_face,
        connection_edge,
    })
}

#[derive(Clone, Copy)]
struct EdgeFrame {
    start: XYZ<f32>,
    end: XYZ<f32>,
    direction: XYZ<f32>,
    length: f32,
    range: (f32, f32),
}

fn edge_frame(
    topology: &BRepTopology,
    edge_id: EdgeId,
) -> Result<EdgeFrame, PlanarFaceBandSplitError> {
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(PlanarFaceBandSplitError::InvalidFace)?;
    if !matches!(&edge.curve, CurveGeometry::Line { .. }) {
        return Err(PlanarFaceBandSplitError::BoundaryMismatch);
    }
    let start = topology.vertices[edge.start_vertex.0].point;
    let end = topology.vertices[edge.end_vertex.0].point;
    let length = (end - start).length();
    if length <= 0.0 {
        return Err(PlanarFaceBandSplitError::BoundaryMismatch);
    }
    Ok(EdgeFrame {
        start,
        end,
        direction: (end - start) / length,
        length,
        range: edge.parameter_range,
    })
}

fn cut_points(frame: &EdgeFrame, start: f32, end: f32, tolerance: f32) -> Vec<EdgeSplitPoint> {
    [start, end]
        .into_iter()
        .filter(|value| *value > tolerance && *value < 1.0 - tolerance)
        .map(|fraction| split_point(frame, fraction))
        .collect()
}

fn split_point(frame: &EdgeFrame, fraction: f32) -> EdgeSplitPoint {
    EdgeSplitPoint {
        parameter: frame.range.0 + (frame.range.1 - frame.range.0) * fraction,
        point: frame.start + (frame.end - frame.start) * fraction,
    }
}

fn native_fraction(frame: &EdgeFrame, parameter: f32) -> f32 {
    (parameter - frame.range.0) / (frame.range.1 - frame.range.0)
}

fn find_vertex(
    topology: &BRepTopology,
    point: XYZ<f32>,
    tolerance: f32,
) -> Result<VertexId, PlanarFaceBandSplitError> {
    topology
        .vertices
        .iter()
        .find(|item| (item.point - point).length() <= tolerance)
        .map(|item| item.id)
        .ok_or(PlanarFaceBandSplitError::TrackingFailure)
}

fn point_on_edge(
    topology: &BRepTopology,
    edge_id: EdgeId,
    point: XYZ<f32>,
    tolerance: f32,
) -> bool {
    let edge = &topology.edges[edge_id.0];
    let start = topology.vertices[edge.start_vertex.0].point;
    let end = topology.vertices[edge.end_vertex.0].point;
    let span = end - start;
    let length2 = span.dot(span);
    if length2 <= tolerance * tolerance {
        return false;
    }
    let fraction = (point - start).dot(span) / length2;
    fraction >= -tolerance
        && fraction <= 1.0 + tolerance
        && (start + span * fraction - point).length() <= tolerance
}

fn planar_pcurve(
    topology: &BRepTopology,
    face_id: FaceId,
    start: XYZ<f32>,
    end: XYZ<f32>,
) -> Result<ParametricCurve2D, PlanarFaceBandSplitError> {
    let SurfaceGeometry::Plane(plane) = &topology.faces[face_id.0].surface else {
        return Err(PlanarFaceBandSplitError::UnsupportedSurface);
    };
    let uv = |point: XYZ<f32>| {
        let delta = point - plane.origin;
        [
            delta.dot(plane.u_axis) / plane.u_axis.dot(plane.u_axis),
            delta.dot(plane.v_axis) / plane.v_axis.dot(plane.v_axis),
        ]
    };
    let a = uv(start);
    let b = uv(end);
    Ok(ParametricCurve2D::Line {
        origin: a,
        direction: [b[0] - a[0], b[1] - a[1]],
    })
}

fn face_contains_edge(topology: &BRepTopology, face_id: FaceId, edge_id: EdgeId) -> bool {
    let face = &topology.faces[face_id.0];
    topology.loops[face.outer_loop.0]
        .edges
        .iter()
        .any(|item| item.edge_id == edge_id)
}
