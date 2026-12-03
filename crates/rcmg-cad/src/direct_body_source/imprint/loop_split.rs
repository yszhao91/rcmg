//! 印刻数据投影；严格面域准入/孔归属/拓扑split全部复用原公共实现。
use super::super::{DirectBodyPlane, DirectBodySourceError as Error, validate};
use crate::exact_edge_direction::CanonicalEdgeDirection;
use alloc::vec::Vec;
use rcmg_topo::{
    BRepTopology, EdgeOrientation, ExactParameterFaceDomain, ExactParameterLoop, FaceId,
    FaceSplitOccurrence, FaceSplitResult, OrientedPCurveSegment, PCurveDomainOptions,
    ParameterFaceLocation,
};

pub(super) fn split(
    topology: &mut BRepTopology,
    face: FaceId,
    profile: &crate::ExactProfileLoop,
    plane: DirectBodyPlane,
    tolerance: f32,
) -> Result<FaceSplitResult, Error> {
    let coordinates = crate::exact_planar_pcurve::PlanarCoordinates::try_from_axes(
        validate::xyz(plane.origin),
        validate::xyz(plane.u_axis),
        validate::xyz(plane.v_axis),
        tolerance,
    )
    .map_err(Error::PlanarCoordinates)?;
    let options = PCurveDomainOptions {
        tolerance: coordinates
            .parameter_tolerance()
            .map_err(Error::PlanarCoordinates)?,
        max_depth: 12,
    };
    let domain = ExactParameterFaceDomain::from_topology(topology, face)
        .map_err(|_| Error::InvalidTopology("原面参数域无效"))?;
    let classifier = domain
        .tessellate(options)
        .map_err(|_| Error::InvalidTopology("原面参数域无法解析"))?;
    let plane = rcmg_surface::PlaneSurface {
        origin: validate::xyz(plane.origin),
        u_axis: validate::xyz(plane.u_axis),
        v_axis: validate::xyz(plane.v_axis),
    };
    let mut separator = Vec::new();
    let vertices = profile
        .edges
        .iter()
        .map(|edge| topology.add_vertex(edge.start))
        .collect::<Vec<_>>();
    for (index, edge) in profile.edges.iter().enumerate() {
        // 轮廓可反向行进；BRep原生区间必须递增，方向复用挤出内核的同一适配。
        let direction = CanonicalEdgeDirection::from_profile(
            vertices[index],
            vertices[(index + 1) % vertices.len()],
            edge.parameter_range,
        );
        let pcurve = crate::exact_planar_pcurve::project_planar_curve(
            &edge.curve,
            direction.parameter_range,
            plane,
            tolerance,
        )
        .map_err(|_| Error::InvalidTopology("印刻边无法投影原面"))?;
        let start = pcurve
            .evaluate(edge.parameter_range.0)
            .map_err(|_| Error::InvalidTopology("印刻pcurve无效"))?;
        let end = pcurve
            .evaluate(edge.parameter_range.1)
            .map_err(|_| Error::InvalidTopology("印刻pcurve无效"))?;
        if classifier.classify(start) != ParameterFaceLocation::Inside
            || classifier.classify(end) != ParameterFaceLocation::Inside
            || !classifier.segment_crossings(start, end, 0.0).is_empty()
        {
            return Err(Error::BoundaryCrossing);
        }
        let id = topology.add_edge(
            direction.start_vertex,
            direction.end_vertex,
            edge.curve.clone(),
            direction.parameter_range,
        );
        separator.push(FaceSplitOccurrence {
            edge: direction.along_profile(id),
            pcurve,
            parameter_range: direction.parameter_range,
        });
    }
    split_existing_loop(topology, face, &separator, &domain, options)
}

/// 复用调用方已证明严格面内的真实边环；分区/孔归属算法只有原实现一份。
pub(in crate::direct_body_source) fn split_existing_loop(
    topology: &mut BRepTopology,
    face: FaceId,
    separator: &[FaceSplitOccurrence],
    domain: &ExactParameterFaceDomain,
    options: PCurveDomainOptions,
) -> Result<FaceSplitResult, Error> {
    let boundary = ExactParameterLoop {
        segments: separator
            .iter()
            .map(|item| OrientedPCurveSegment {
                curve: item.pcurve.clone(),
                parameter_range: item.parameter_range,
                reversed: item.edge.orientation == EdgeOrientation::Reversed,
            })
            .collect(),
    };
    let captured = crate::exact_loop_assignment::classify_inner_loops(
        &topology.faces[face.0].inner_loops,
        &domain.holes,
        &boundary,
        0.0,
        options,
    )
    .map_err(Error::LoopAssignment)?;
    rcmg_topo::split_brep_face_by_closed_loop(topology, face, separator, &captured)
        .map_err(Error::FaceSplit)
}

#[cfg(test)]
#[path = "loop_split/tests.rs"]
mod tests;
