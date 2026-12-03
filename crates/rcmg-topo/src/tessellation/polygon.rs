//! 基于统一网格内核的平面修剪环三角化。

use alloc::vec::Vec;
use core::num::NonZeroUsize;
use rcmg_core::XYZ;
use rcmg_mesh::{
    MetricBoundary, PlanarPolygonVertex, PolygonBoundaryPolicy, PolygonTriangulationOptions,
    PolygonWorkError, triangulate_planar_polygon_with_work_and_boundary,
};

use super::{
    TessellationError, TessellationUvPoint,
    work::{self, TessellationWorkError},
};
use crate::EdgeId;
use core::convert::Infallible;
mod metric;
use metric::{clean_ring, ring_tolerance};

#[derive(Clone, Copy)]
pub(super) struct Vertex {
    pub uv: [f32; 2],
    pub world: XYZ<f32>,
    /// 此边界顶点沿环前进的下一段作者拓扑边；非修剪边界为 None。
    pub boundary_edge: Option<EdgeId>,
}

/// 三角形各边对应的原作者拓扑边；数组顺序为 0-1、1-2、2-0。
#[derive(Clone, Copy)]
pub(super) struct SourceTriangle {
    pub vertices: [XYZ<f32>; 3],
    edge_sources: [Option<NonZeroUsize>; 3],
}

impl SourceTriangle {
    pub(super) fn reverse_winding(&mut self) {
        self.vertices.swap(1, 2);
        self.edge_sources = [
            self.edge_sources[2],
            self.edge_sources[1],
            self.edge_sources[0],
        ];
    }

    pub(super) fn edge_source(&self, side: usize) -> Option<EdgeId> {
        self.edge_sources
            .get(side)
            .copied()
            .flatten()
            .map(|encoded| EdgeId(encoded.get() - 1))
    }

    pub(super) const fn plain(vertices: [XYZ<f32>; 3]) -> Self {
        Self {
            vertices,
            edge_sources: [None; 3],
        }
    }
}

#[derive(Clone, Copy)]
struct VertexPayload {
    world: XYZ<f32>,
    ring: usize,
    vertex: usize,
    ring_len: usize,
    outgoing_edge: Option<EdgeId>,
}

pub(super) fn triangulate(
    outer: Vec<Vertex>,
    holes: Vec<Vec<Vertex>>,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    work::without_stop(triangulate_with_work(outer, holes, &mut |_| {
        Ok::<(), Infallible>(())
    }))
}

pub(super) fn triangulate_with_work<E>(
    outer: Vec<Vertex>,
    holes: Vec<Vec<Vertex>>,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationWorkError<E>> {
    triangulate_with_work_and_boundary::<MetricBoundary, E>(outer, holes, work)
}

pub(super) fn triangulate_with_work_and_boundary<P: PolygonBoundaryPolicy, E>(
    outer: Vec<Vertex>,
    holes: Vec<Vec<Vertex>>,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationWorkError<E>> {
    let tolerance = ring_tolerance(&outer, &holes);
    let normalize = |ring| {
        if P::CERTIFIED_F32 {
            ring
        } else {
            clean_ring(ring, tolerance)
        }
    };
    let outer = normalize(outer)
        .into_iter()
        .map(convert)
        .collect::<Vec<_>>();
    let holes = holes
        .into_iter()
        .map(|hole| normalize(hole).into_iter().map(convert).collect())
        .collect::<Vec<_>>();
    triangulate_planar_polygon_with_work_and_boundary::<P, _, _>(
        &outer,
        &holes,
        PolygonTriangulationOptions {
            distance_tolerance: tolerance,
        },
        work,
    )
    .map_err(|error| {
        let reason = match error {
            PolygonWorkError::Geometry(reason) => reason,
            PolygonWorkError::Stopped(cause) => {
                return TessellationWorkError::Stopped {
                    face_id: None,
                    cause,
                };
            }
        };
        // 仅失败时构造原诊断证据；成功路径不复制整份 UV 坐标。
        let outer_vertex_count = outer.len();
        let hole_vertex_counts = holes.iter().map(Vec::len).collect::<Vec<_>>();
        let outer_points = outer
            .iter()
            .map(|vertex| {
                TessellationUvPoint::new([vertex.point[0] as f32, vertex.point[1] as f32])
            })
            .collect::<Vec<_>>();
        let hole_points = holes
            .iter()
            .map(|ring| {
                ring.iter()
                    .map(|vertex| {
                        TessellationUvPoint::new([vertex.point[0] as f32, vertex.point[1] as f32])
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        TessellationWorkError::Geometry(TessellationError::InvalidPolygonTrim {
            reason,
            outer_vertex_count,
            hole_vertex_counts,
            outer_points,
            hole_points,
        })
    })
}

/// 同一多边形内核的来源保留入口；只认清理后原环中的相邻边，不做坐标近邻推断。
pub(super) fn triangulate_with_sources<P: PolygonBoundaryPolicy, E>(
    outer: Vec<Vertex>,
    holes: Vec<Vec<Vertex>>,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<SourceTriangle>, TessellationWorkError<E>> {
    let tolerance = ring_tolerance(&outer, &holes);
    let normalize = |ring: Vec<Vertex>| {
        if P::CERTIFIED_F32 {
            ring
        } else {
            clean_ring(ring, tolerance)
        }
    };
    let outer = source_ring(normalize(outer), 0, work)?;
    let holes = holes
        .into_iter()
        .enumerate()
        .map(|(index, ring)| source_ring(normalize(ring), index + 1, work))
        .collect::<Result<Vec<_>, _>>()?;
    let triangles = triangulate_planar_polygon_with_work_and_boundary::<P, _, _>(
        &outer,
        &holes,
        PolygonTriangulationOptions {
            distance_tolerance: tolerance,
        },
        work,
    )
    .map_err(|error| {
        let reason = match error {
            PolygonWorkError::Geometry(reason) => reason,
            PolygonWorkError::Stopped(cause) => {
                return TessellationWorkError::Stopped {
                    face_id: None,
                    cause,
                };
            }
        };
        polygon_error(reason, &outer, &holes)
    })?;
    let mut output = Vec::with_capacity(triangles.len());
    for triangle in triangles {
        work::charge(work, None, 3)?;
        let edge_sources = [
            encode_edge_source(source_edge(triangle[0], triangle[1])),
            encode_edge_source(source_edge(triangle[1], triangle[2])),
            encode_edge_source(source_edge(triangle[2], triangle[0])),
        ];
        output.push(SourceTriangle {
            vertices: triangle.map(|vertex| vertex.world),
            edge_sources,
        });
    }
    Ok(output)
}

fn encode_edge_source(edge: Option<EdgeId>) -> Option<NonZeroUsize> {
    edge.map(|edge| {
        NonZeroUsize::new(edge.0.checked_add(1).expect("有效拓扑边ID可保留非零编码"))
            .expect("拓扑边ID编码必为非零")
    })
}

fn source_ring<E>(
    ring: Vec<Vertex>,
    ring_id: usize,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<PlanarPolygonVertex<VertexPayload>>, TessellationWorkError<E>> {
    let ring_len = ring.len();
    ring.into_iter()
        .enumerate()
        .map(|(index, vertex)| {
            work::charge(work, None, 1)?;
            Ok(PlanarPolygonVertex {
                point: [f64::from(vertex.uv[0]), f64::from(vertex.uv[1])],
                payload: VertexPayload {
                    world: vertex.world,
                    ring: ring_id,
                    vertex: index,
                    ring_len,
                    outgoing_edge: vertex.boundary_edge,
                },
            })
        })
        .collect()
}

fn source_edge(left: VertexPayload, right: VertexPayload) -> Option<EdgeId> {
    let side = rcmg_mesh::PolygonBoundarySide::between(
        left.ring,
        left.vertex,
        right.ring,
        right.vertex,
        left.ring_len,
    )?;
    if side.reversed {
        right.outgoing_edge
    } else {
        left.outgoing_edge
    }
}

fn polygon_error<E>(
    reason: rcmg_mesh::PolygonTriangulationError,
    outer: &[PlanarPolygonVertex<VertexPayload>],
    holes: &[Vec<PlanarPolygonVertex<VertexPayload>>],
) -> TessellationWorkError<E> {
    let outer_vertex_count = outer.len();
    let hole_vertex_counts = holes.iter().map(Vec::len).collect::<Vec<_>>();
    let outer_points = outer
        .iter()
        .map(|vertex| TessellationUvPoint::new([vertex.point[0] as f32, vertex.point[1] as f32]))
        .collect();
    let hole_points = holes
        .iter()
        .map(|ring| {
            ring.iter()
                .map(|vertex| {
                    TessellationUvPoint::new([vertex.point[0] as f32, vertex.point[1] as f32])
                })
                .collect()
        })
        .collect();
    TessellationWorkError::Geometry(TessellationError::InvalidPolygonTrim {
        reason,
        outer_vertex_count,
        hole_vertex_counts,
        outer_points,
        hole_points,
    })
}

fn convert(vertex: Vertex) -> PlanarPolygonVertex<XYZ<f32>> {
    PlanarPolygonVertex {
        point: [vertex.uv[0] as f64, vertex.uv[1] as f64],
        payload: vertex.world,
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "polygon_diagnostics_tests.rs"]
mod diagnostics_tests;
