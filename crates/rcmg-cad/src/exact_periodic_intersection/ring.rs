//! 空间闭合而参数开割的整圈链，逐Graph片保持真实Topo边/occurrence/映射。
use crate::{
    ExactAnalyticSurface, ExactIntersectionGraph, FaceIntersectionChain,
    IntersectionMaterializeError, IntersectionMaterializeOptions, MaterializedIntersectionEdge,
    exact_intersection_curve_brep::brep_curve, exact_intersection_materialize::node_vertices,
};
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeProjectionOptions, FaceId, FaceSplitOccurrence, OrientedEdge,
};
/// 处理横截圆柱的整圈交线；非绕行闭环交回普通闭环物化器。
pub(crate) fn materialize_ring(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: FaceId,
    surface: ExactAnalyticSurface,
    options: IntersectionMaterializeOptions,
) -> Result<Option<Vec<MaterializedIntersectionEdge>>, IntersectionMaterializeError> {
    let ExactAnalyticSurface::Cylinder(cylinder) = surface else {
        return Ok(None);
    };
    let Some(prepared) = super::chain::prepare(graph, chain)? else {
        return Ok(None);
    };
    let circle = prepared.circle;
    if cylinder.axis.normalize().cross(circle.normal).length() > options.geometric_tolerance {
        return Ok(None);
    }
    if !topology.faces[target_face.0].inner_loops.is_empty() {
        return Err(IntersectionMaterializeError::UnsupportedBoundaryTopology);
    }
    let mut candidate = topology.clone();
    // 图级缝对齐只负责统一交线身份；物化必须以当前谱系叶子面的实际缝边为准。
    // 否则同一圆柱连续被多个横截环分裂后，旧图节点可能不再落在当前叶子边界上。
    let boundary = &candidate.loops[candidate.faces[target_face.0].outer_loop.0].edges;
    let seam = boundary
        .iter()
        .find(|item| {
            boundary
                .iter()
                .filter(|other| other.edge_id == item.edge_id)
                .count()
                == 2
                && matches!(
                    candidate.edges[item.edge_id.0].curve,
                    CurveGeometry::Line { .. }
                )
        })
        .ok_or(IntersectionMaterializeError::UnsupportedBoundaryTopology)?;
    let CurveGeometry::Line {
        start: seam_start,
        end: seam_end,
    } = &candidate.edges[seam.edge_id.0].curve
    else {
        return Err(IntersectionMaterializeError::UnsupportedBoundaryTopology);
    };
    let point = graph.nodes[prepared.first.0].point;
    let scale = [
        seam_start.x.abs(),
        seam_start.y.abs(),
        seam_start.z.abs(),
        seam_end.x.abs(),
        seam_end.y.abs(),
        seam_end.z.abs(),
        point.x.abs(),
        point.y.abs(),
        point.z.abs(),
        circle.radius.abs(),
    ]
    .into_iter()
    .fold(1.0_f32, f32::max);
    let anchor_tolerance = options.geometric_tolerance.max(scale * f32::EPSILON * 8.0);
    let anchor = rcmg_topo::anchor_face_boundary_point(
        &mut candidate,
        target_face,
        point,
        EdgeProjectionOptions {
            geometric_tolerance: anchor_tolerance,
            parameter_tolerance: options.parameter_tolerance,
            ..EdgeProjectionOptions::default()
        },
    )
    .map_err(IntersectionMaterializeError::BoundaryAnchor)?;
    let sign = cylinder.axis.dot(circle.normal).signum();
    let pcurve = super::pcurve::ring_pcurve(
        &candidate,
        target_face,
        anchor.vertex_id,
        prepared.range,
        sign,
    )?;
    let mut vertices = BTreeMap::new();
    vertices.insert(prepared.first, anchor.vertex_id);
    let mut occurrences = Vec::with_capacity(prepared.edges.len());
    let mut mappings = Vec::with_capacity(prepared.edges.len());
    for ordered in &prepared.edges {
        let edge = &graph.edges[ordered.edge_id.0];
        let (curve, range) = brep_curve(&edge.curve, edge.parameter_range)?;
        let mut endpoint = |node: crate::IntersectionNodeId, parameter: f32, start: bool| {
            if prepared.single {
                return Ok(anchor.vertex_id);
            }
            let curve_point = edge.curve.evaluate(parameter);
            if let Some(&id) = vertices.get(&node) {
                return node_vertices::existing(
                    &mut candidate,
                    id,
                    curve_point,
                    edge.id,
                    start,
                    options.geometric_tolerance,
                );
            }
            let id = node_vertices::fresh(
                &mut candidate,
                graph.nodes[node.0].point,
                curve_point,
                edge.id,
                start,
                graph.tolerance,
                options.geometric_tolerance,
            )?;
            vertices.insert(node, id);
            Ok(id)
        };
        let start = endpoint(edge.start, edge.parameter_range.0, true)?;
        let end = endpoint(edge.end, edge.parameter_range.1, false)?;
        let brep_edge = candidate.add_edge(start, end, curve, range);
        candidate.edges[brep_edge.0].degenerate = false;
        occurrences.push(FaceSplitOccurrence {
            edge: if ordered.forward {
                OrientedEdge::forward(brep_edge)
            } else {
                OrientedEdge::reversed(brep_edge)
            },
            pcurve: pcurve.clone(),
            parameter_range: range,
        });
        mappings.push(MaterializedIntersectionEdge::new(
            edge,
            edge.parameter_range,
            brep_edge,
            range,
            false,
            chain.face,
            target_face,
        ));
    }
    rcmg_topo::split_brep_face_by_periodic_chain(&mut candidate, target_face, &occurrences, &[])
        .map_err(IntersectionMaterializeError::OpenFaceSplit)?;
    *topology = candidate;
    Ok(Some(mappings))
}
