//! 平面修剪面的原采样/投影借用同一工作检查点。

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_mesh::PolygonBoundaryPolicy;
use rcmg_surface::PlaneSurface;

use super::{
    TessellationError, TessellationOptions, curve, polygon,
    work::{self, TessellationWorkError},
};
use crate::{BRepFace, BRepTopology, LoopId};

pub(super) fn tessellate_with_boundary_and_sources<P: PolygonBoundaryPolicy, E>(
    brep: &BRepTopology,
    face: &BRepFace,
    surface: &PlaneSurface<f32>,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<polygon::SourceTriangle>, TessellationWorkError<E>> {
    let sampling_trace = rcmg_core::diagnostics::stage("topo-plane-sampling");
    let outer = sample_loop_with_edges::<P, E>(brep, face.outer_loop, options, work)?;
    let mut holes = Vec::new();
    for &id in &face.inner_loops {
        let boundary = brep
            .get_loop(id)
            .ok_or(TessellationError::InvalidTopology("内环不存在"))?;
        // 原边数量计入只读预检工作；停止必须先于边界资格与采样，不能吞取消。
        work::charge(work, Some(face.id), boundary.edges.len())?;
        if crate::pcurve_domain::collapsed_boundary::planar_loop_anchor(brep, face.id, id)
            .map_err(TessellationError::ParameterDomain)?
            .is_none()
        {
            holes.push(sample_loop_with_edges::<P, E>(brep, id, options, work)?);
        }
    }
    drop(sampling_trace);
    if rcmg_core::diagnostics::timing_enabled() {
        rcmg_core::diagnostics::data(format_args!(
            "topo-plane rings={} outer_vertices={} hole_vertices={}",
            holes.len() + 1,
            outer.len(),
            holes.iter().map(Vec::len).sum::<usize>(),
        ));
    }
    let projection_trace = rcmg_core::diagnostics::stage("topo-plane-projection");
    let outer = project_ring(outer, surface, work)?;
    let holes = holes
        .into_iter()
        .map(|ring| project_ring(ring, surface, work))
        .collect::<Result<Vec<_>, _>>()?;
    drop(projection_trace);
    // 所有Plane按同一原Loop的UV采样绕序对齐；弦高不能充当相邻边的身份容差。
    // Metric仍是采样边界，不因此获得原曲线/严格Line资格；这里只认证这份采样多边形的方向。
    let reversed = {
        work::charge(work, Some(face.id), outer.len())?;
        let sign = rcmg_geometry::oriented_line_area_exact_f32(
            (0..outer.len()).map(|at| (outer[at].uv, outer[(at + 1) % outer.len()].uv)),
        )
        .map_err(|_| TessellationError::InvalidTrim("平面采样边界方向无法认证"))?
        .sign();
        if sign == 0 {
            return Err(TessellationError::InvalidTrim("平面采样边界面积为零").into());
        }
        sign < 0
    };
    let polygon_trace = rcmg_core::diagnostics::stage("topo-plane-polygon");
    let mut triangles = polygon::triangulate_with_sources::<P, E>(outer, holes, work)?;
    drop(polygon_trace);
    if reversed {
        for triangle in &mut triangles {
            triangle.reverse_winding();
        }
    }
    Ok(triangles)
}

fn project_ring<E>(
    ring: Vec<BoundaryPoint>,
    surface: &PlaneSurface<f32>,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<polygon::Vertex>, TessellationWorkError<E>> {
    ring.into_iter()
        .map(|point| {
            work::charge(work, None, 1)?;
            let delta = point.world - surface.origin;
            Ok(polygon::Vertex {
                uv: [delta.dot(surface.u_axis), delta.dot(surface.v_axis)],
                world: point.world,
                boundary_edge: Some(point.edge),
            })
        })
        .collect()
}

/// 借原Plane边界采样正文按Loop顺序返回不重复末点的世界边界。
/// 完整Source/native残差由调用者验证；严格策略消费真实VertexId闭合及存储端点，
/// 不重算原生参数或容差焊点。工作回调失败原样Stopped，不返回部分边界。
/// options须为原已验证正有限弦高；本出口复用原Loop/edge工作账本。
pub fn sample_loop<P: PolygonBoundaryPolicy, E>(
    brep: &BRepTopology,
    id: LoopId,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<XYZ<f32>>, TessellationWorkError<E>> {
    Ok(sample_loop_with_edges::<P, E>(brep, id, options, work)?
        .into_iter()
        .map(|point| point.world)
        .collect())
}

#[derive(Clone, Copy)]
struct BoundaryPoint {
    world: XYZ<f32>,
    edge: crate::EdgeId,
}

fn sample_loop_with_edges<P: PolygonBoundaryPolicy, E>(
    brep: &BRepTopology,
    id: LoopId,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<BoundaryPoint>, TessellationWorkError<E>> {
    if !options.chord_tolerance.is_finite() || options.chord_tolerance <= 0.0 {
        return Err(TessellationError::InvalidTopology("弦高容差必须为正有限数").into());
    }
    let loop_item = brep
        .get_loop(id)
        .ok_or(TessellationError::InvalidTopology("修剪环不存在"))?;
    let mut output = Vec::<BoundaryPoint>::new();
    let mut first_vertex = None;
    let mut previous_end = None;
    for edge in &loop_item.edges {
        if P::CERTIFIED_F32 {
            work::charge(work, None, 1)?;
            let item = brep
                .get_edge(edge.edge_id)
                .ok_or(TessellationError::InvalidTopology("严格环引用边不存在"))?;
            let (start, end) = if edge.orientation == crate::EdgeOrientation::Reversed {
                (item.end_vertex, item.start_vertex)
            } else {
                (item.start_vertex, item.end_vertex)
            };
            if previous_end.is_some_and(|old| old != start) {
                return Err(TessellationError::InvalidTopology("严格Line环端口ID不连续").into());
            }
            first_vertex.get_or_insert(start);
            previous_end = Some(end);
        }
        let mut sample =
            curve::sample_oriented_edge_with_work_and_boundary::<P, E>(brep, edge, options, work)?;
        // 完整直线的 1 端以 a+(b-a) 求值可能损失一位。仅在两端与拓扑
        // 精确对应、未退化且偏差在顶点容差内时，面边界复用已存端点。
        if !P::CERTIFIED_F32
            && sample.len() == 2
            && sample[0] != sample[1]
            && let Some(line) = brep.get_edge(edge.edge_id)
            && line.parameter_range == (0., 1.)
            && let crate::CurveGeometry::Line { start, end } = line.curve
            && let (Some(a), Some(b)) = (
                brep.get_vertex(line.start_vertex),
                brep.get_vertex(line.end_vertex),
            )
            && a.point == start
            && b.point == end
        {
            let [u, v] = if edge.orientation == crate::EdgeOrientation::Forward {
                [a, b]
            } else {
                [b, a]
            };
            if (sample[0] - u.point).length() <= u.tolerance
                && (sample[1] - v.point).length() <= v.tolerance
            {
                sample[0] = u.point;
                sample[1] = v.point;
            }
        }
        if !output.is_empty()
            && let Some(last) = output.last_mut()
        {
            // Loop采样省略新边首点；此前末点现在以该拓扑边作为出段身份。
            last.edge = edge.edge_id;
        }
        for point in sample.into_iter().skip(usize::from(!output.is_empty())) {
            work::charge(work, None, 1)?;
            output.push(BoundaryPoint {
                world: point,
                edge: edge.edge_id,
            });
        }
    }
    if P::CERTIFIED_F32 {
        if first_vertex != previous_end
            || output.first().map(|point| point.world) != output.last().map(|point| point.world)
        {
            return Err(TessellationError::InvalidTopology("严格Line环没有以原端口闭合").into());
        }
        output.pop();
    } else if output.len() > 2
        && (output[0].world - output.last().expect("至少三个边界采样点").world).length()
            <= options.chord_tolerance
    {
        output.pop();
    }
    if output.len() < 3 {
        return Err(TessellationError::InvalidTrim("修剪环顶点不足").into());
    }
    Ok(output)
}
