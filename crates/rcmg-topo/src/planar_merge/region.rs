use super::*;
use crate::{
    EdgeOrientation, ExactParameterFaceDomain, ExactParameterLoop, FaceSplitOccurrence,
    OrientedPCurveSegment, PCurveDomainOptions, PlanarBRepRegion,
};
use rcmg_surface::PlaneSurface;

pub(super) fn build<P: PlanarBRepProjection>(
    source: &BRepTopology,
    domain: &crate::BRepErasedFaceDomain,
    plane: PlaneSurface<f32>,
    projection: &mut P,
) -> Result<PlanarBRepRegion, PlanarBRepMergeError<P::Error>> {
    use PlanarBRepMergeError as Error;
    // 边界pcurve已有端点锚定及误差合同，不能从3D支撑重投影丢掉它。
    // 同框保原值，异框由原投影Owner转换原pcurve，均不改变一维t。
    let retained = source
        .pcurves
        .iter()
        .filter(|p| domain.sources.contains(&p.face_id))
        .map(|p| (p.edge_id, p))
        .collect::<alloc::collections::BTreeMap<_, _>>();
    let mut rings = Vec::with_capacity(domain.boundaries.len());
    let mut parameters = Vec::with_capacity(domain.boundaries.len());
    for boundary in &domain.boundaries {
        let mut ring = Vec::with_capacity(boundary.len());
        let mut segments = Vec::with_capacity(boundary.len());
        for &edge in boundary {
            let original = &source.edges[edge.edge_id.0];
            let pcurve = if let Some(previous) = retained.get(&edge.edge_id)
                && previous.parameter_range == original.parameter_range
            {
                let SurfaceGeometry::Plane(previous_plane) =
                    source.faces[previous.face_id.0].surface
                else {
                    return Err(Error::InvalidSelection);
                };
                if previous_plane == plane {
                    previous.curve.clone()
                } else {
                    projection
                        .reframe(&previous.curve, previous_plane, plane)
                        .map_err(Error::Projection)?
                }
            } else {
                projection
                    .project(&original.curve, original.parameter_range, plane)
                    .map_err(Error::Projection)?
            };
            segments.push(OrientedPCurveSegment {
                curve: pcurve.clone(),
                parameter_range: original.parameter_range,
                reversed: edge.orientation == EdgeOrientation::Reversed,
            });
            ring.push(FaceSplitOccurrence {
                edge,
                pcurve,
                parameter_range: original.parameter_range,
            });
        }
        rings.push(ring);
        parameters.push(ExactParameterLoop { segments });
    }
    let reference = ExactParameterFaceDomain::from_topology(source, domain.sources[0])
        .inspect_err(|error| {
            diagnostic::domain_failure("source-reference", source, domain, &parameters, None, error)
        })
        .map_err(Error::Domain)?;
    let tolerance = projection
        .parameter_tolerance(plane)
        .map_err(Error::Projection)?;
    let mut material = Vec::with_capacity(parameters.len());
    for (ring, parameters) in domain.boundaries.iter().zip(&parameters) {
        let collapsed =
            crate::pcurve_domain::collapsed_boundary::declared_point_anchor(source, ring)
                .map_err(Error::Domain)?
                .is_some();
        if collapsed {
            crate::pcurve_domain::collapsed_boundary::validate_parameters(parameters)
                .map_err(Error::Domain)?;
        }
        material.push(!collapsed);
    }
    let outer = crate::pcurve_domain::connected_parameter_outer_boundary_view(
        &reference.outer,
        parameters
            .iter()
            .enumerate()
            .filter(|(index, _)| material[*index]),
        PCurveDomainOptions {
            tolerance,
            max_depth: 20,
        },
    )
    .inspect_err(|error| {
        diagnostic::domain_failure(
            "boundary-roles",
            source,
            domain,
            &parameters,
            Some((&reference.outer, tolerance)),
            error,
        )
    })
    .map_err(Error::Domain)?;
    let outer = rings.remove(outer);
    Ok(PlanarBRepRegion {
        outer,
        inner: rings,
    })
}

mod diagnostic;
