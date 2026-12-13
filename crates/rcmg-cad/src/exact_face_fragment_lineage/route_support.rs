//! 路由的资格、原面域与包含关系；不拥有谱系或第二份参数模型。
use super::*;

/// 只在显式追踪且实际失败时输出有限结构上下文，不打印整张曲线/拓扑。
#[track_caller]
pub(super) fn invalid_input(
    stage: &str,
    lineage: &FaceFragmentLineage,
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
) -> FaceFragmentLineageError {
    #[cfg(feature = "std")]
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
        let ids = chain
            .ordered_edges
            .iter()
            .take(8)
            .map(|e| e.edge_id)
            .collect::<Vec<_>>();
        let missing = chain
            .ordered_edges
            .iter()
            .filter(|e| graph.edges.get(e.edge_id.0).is_none())
            .count();
        eprintln!(
            "RCMG route invalid input: stage={stage}, location={}, source={:?}, chain_face={:?}, chain_kind={:?}, chain_len={}, edge_ids={ids:?}, missing_edges={missing}, graph_edges={}, graph_validation={:?}, descendants={}, invalid_descendants={}, topology_faces={}",
            std::panic::Location::caller(),
            lineage.source_face,
            chain.face,
            chain.kind,
            chain.ordered_edges.len(),
            graph.edges.len(),
            graph.validate_detailed(),
            lineage.descendants.len(),
            lineage
                .descendants
                .iter()
                .filter(|f| topology.faces.get(f.0).is_none())
                .count(),
            topology.faces.len()
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (stage, lineage, topology, graph, chain);
    FaceFragmentLineageError::InvalidInput
}

pub(crate) const fn route_curve_kind(curve: &rcmg_topo::CurveGeometry) -> &'static str {
    match curve {
        rcmg_topo::CurveGeometry::Line { .. } => "line",
        rcmg_topo::CurveGeometry::Arc { .. } => "arc",
        rcmg_topo::CurveGeometry::CircularArc { .. } => "circular-arc",
        rcmg_topo::CurveGeometry::Nurbs(_) => "nurbs",
        rcmg_topo::CurveGeometry::SweepRail { .. } => "sweep-rail",
        rcmg_topo::CurveGeometry::LoftRail { .. } => "loft-rail",
    }
}

pub(super) fn validate_route_input(
    lineage: &FaceFragmentLineage,
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    options: IntersectionMaterializeOptions,
) -> Result<(), FaceFragmentLineageError> {
    if chain.face != lineage.source_face
        || chain.ordered_edges.is_empty()
        || !matches!(
            chain.kind,
            IntersectionComponentKind::ClosedLoop | IntersectionComponentKind::OpenChain
        )
        || lineage.descendants.is_empty()
        || lineage
            .descendants
            .iter()
            .any(|face| topology.faces.get(face.0).is_none())
        || graph.validate().is_err()
        || !options.parameter_tolerance.is_finite()
        || options.parameter_tolerance <= 0.0
        || !options.surface_tolerance.is_finite()
        || options.surface_tolerance <= 0.0
        || options.max_depth == 0
    {
        return Err(
            if matches!(
                chain.kind,
                IntersectionComponentKind::Junction | IntersectionComponentKind::Degenerate
            ) {
                FaceFragmentLineageError::UnsupportedChainKind
            } else {
                invalid_input("route-input-validation", lineage, topology, graph, chain)
            },
        );
    }
    Ok(())
}

pub(super) fn build_domains(
    topology: &BRepTopology,
    descendants: &[FaceId],
    u_period: f32,
    parameter_tolerance: f32,
    options: IntersectionMaterializeOptions,
    surface: crate::exact_intersection_trim::FaceParameterization<'_>,
) -> Result<Vec<(FaceId, TessellatedParameterFace)>, FaceFragmentLineageError> {
    let domain_options = PCurveDomainOptions {
        tolerance: parameter_tolerance,
        max_depth: options.max_depth,
    };
    descendants
        .iter()
        .copied()
        .map(|face| {
            let domain = ExactParameterFaceDomain::from_topology(topology, face)
                .and_then(|domain| {
                    let result=domain.tessellate_periodic(domain_options,u_period);
                    match result {
                        Err(error @ rcmg_topo::PCurveDomainError::OpenLoop{..})=>match surface.certified_continuity_budget(topology,face,options.geometric_tolerance) {
                            Some(budget)=>domain.tessellate_periodic_with_continuity(domain_options,u_period,budget),
                            None=>Err(error),
                        },
                        other=>other,
                    }
                })
                .map_err(|error| {
                    #[cfg(feature = "std")]
                    if crate::exact_boolean_trace::enabled() {
                        let loops = core::iter::once(topology.faces[face.0].outer_loop)
                            .chain(topology.faces[face.0].inner_loops.iter().copied())
                            .take(8).collect::<Vec<_>>();
                        for ring in loops {
                            for p in topology.pcurves.iter().filter(|p|p.face_id==face&&p.loop_id==ring&&p.edge_index<3) {
                                let details=match &p.curve {
                                    rcmg_topo::ParametricCurve2D::Line{..}|rcmg_topo::ParametricCurve2D::CircularArc{..}|rcmg_topo::ParametricCurve2D::EllipseArc{..}=>alloc::format!("{:?}",p.curve),
                                    _=>"nonlinear coefficients omitted".into(),
                                };
                                eprintln!("RCMG domain junction: face={face:?}, loop={ring:?}, at={}, edge={:?}, range={:?}, endpoints={:?}/{:?}, curve={details}",p.edge_index,p.edge_id,p.parameter_range,p.curve.evaluate(p.parameter_range.0),p.curve.evaluate(p.parameter_range.1));
                            }
                        }
                    }
                    FaceFragmentLineageError::ParameterDomain(face, error)
                })?;
            Ok((face, domain))
        })
        .collect()
}

pub(super) fn retain_containing(
    candidates: &mut Vec<FaceId>,
    domains: &[(FaceId, TessellatedParameterFace)],
    uv: [f32; 2],
    u_period: f32,
) -> Result<bool, FaceFragmentLineageError> {
    let inside = domains
        .iter()
        .filter_map(|(face, domain)| {
            (domain.classify_periodic(uv, u_period) == ParameterFaceLocation::Inside)
                .then_some(*face)
        })
        .collect::<Vec<_>>();
    let containing = if inside.is_empty() {
        domains
            .iter()
            .filter_map(|(face, domain)| {
                (domain.classify_periodic(uv, u_period) == ParameterFaceLocation::Boundary)
                    .then_some(*face)
            })
            .collect::<Vec<_>>()
    } else {
        inside
    };
    if containing.is_empty() {
        return Ok(false);
    }
    candidates.retain(|face| containing.contains(face));
    if candidates.is_empty() {
        return Err(FaceFragmentLineageError::CrossesDescendants);
    }
    Ok(true)
}
