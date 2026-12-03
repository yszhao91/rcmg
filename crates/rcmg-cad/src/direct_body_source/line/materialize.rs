//! 把确证完整边/闭圈映射写入原BRep；不复制求交、组面或根算法。
use super::super::{
    DirectBodyElementEvolution, DirectBodyElementKind as Kind, DirectBodyElementRef,
    DirectBodySource, DirectBodySourceError as SourceError, identity, imprint,
};
use super::{
    DirectBodyLineBudget, DirectBodyLineChange, DirectBodyLineError as Error,
    arrangement::Plan,
    input::{self, Prepared},
};
use alloc::{string::String, vec, vec::Vec};
use rcmg_topo::{CurveGeometry, EdgeId, FaceSplitOccurrence, OrientedEdge};
mod root_face;

pub(super) fn apply(
    previous: &DirectBodySource,
    prepared: Prepared,
    plan: Plan,
    budget: DirectBodyLineBudget,
    preserved: &mut identity::Preserved,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineChange, Error> {
    let Prepared {
        mut decoded,
        face_domain,
        plane,
        points,
        ..
    } = prepared;
    let root_plane = face_domain.is_none();
    let topology = &mut decoded.topology;
    let a = plan.vertices[0].unwrap_or_else(|| topology.add_vertex(points[0]));
    let b = plan.vertices[1].unwrap_or_else(|| topology.add_vertex(points[1]));
    let inserted = topology.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: points[0],
            end: points[1],
        },
        (0.0, 1.0),
    );
    let mut created_face = None;
    let split = if let (Some(boundary), Some(context)) = (&plan.boundary, face_domain) {
        let input::FaceDomain {
            face,
            domain,
            domain_options,
        } = context;
        let audit = imprint::area::PartitionAudit::new(topology, face, previous.tolerance)?;
        let separator = boundary
            .iter()
            .map(|at| {
                let half = &plan.graph.half_edges[*at];
                let id = EdgeId(half.source_id);
                let edge = &topology.edges[id.0];
                let pcurve = crate::exact_planar_pcurve::project_planar_curve(
                    &edge.curve,
                    edge.parameter_range,
                    plane,
                    previous.tolerance,
                )
                .map_err(SourceError::PlanarCoordinates)?;
                Ok(FaceSplitOccurrence {
                    edge: if half.parameter_start == 0.0 {
                        OrientedEdge::forward(id)
                    } else {
                        OrientedEdge::reversed(id)
                    },
                    pcurve,
                    parameter_range: edge.parameter_range,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let result = imprint::loop_split::split_existing_loop(
            topology,
            face,
            &separator,
            &domain,
            domain_options,
        )?;
        audit.validate(topology, [result.outside_face, result.inside_face])?;
        // 原面一分为二，稠密槽保留不等于旧稳定Face身份保留。
        preserved.remove(&(Kind::Face, face.0));
        Some(result)
    } else {
        if let Some(boundary) = &plan.boundary {
            created_face = Some(root_face::append(
                topology,
                plane,
                &plan.graph,
                boundary,
                previous.tolerance,
            )?);
        }
        None
    };
    let roots = rcmg_topo::exact_validation::infer_exact_brep_roots(topology)
        .map_err(SourceError::Roots)?;
    input::check_output_budget(topology, roots.roots().len(), previous, budget)?;
    // 同一完整validator先于持久ID申请；Root闭圈不得靠编码失败留下ID副作用。
    if root_plane {
        super::super::validate::with_roots(topology, previous.tolerance, &roots)?;
    }
    let next =
        identity::encode_with_roots(previous, topology, roots.roots(), preserved, allocator)?;
    let modified = split
        .map(|result| DirectBodyElementEvolution {
            source: DirectBodyElementRef {
                kind: Kind::Face,
                id: previous.faces[result.outside_face.0].id.clone(),
            },
            results: [result.outside_face, result.inside_face]
                .into_iter()
                .map(|id| DirectBodyElementRef {
                    kind: Kind::Face,
                    id: next.faces[id.0].id.clone(),
                })
                .collect(),
        })
        .into_iter()
        .collect();
    let evolution = identity::evolution(previous, &next, modified);
    let endpoint_vertices = [a, b].map(|id| next.vertices[id.0].id.clone());
    Ok(DirectBodyLineChange {
        endpoint_vertices,
        inserted_edges: vec![next.edges[inserted.0].id.clone()],
        primary_face: split
            .map(|result| result.inside_face)
            .or(created_face)
            .map(|id| next.faces[id.0].id.clone()),
        source: next,
        evolution,
    })
}
