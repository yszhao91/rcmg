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
    let mut rings = Vec::with_capacity(domain.boundaries.len());
    let mut parameters = Vec::with_capacity(domain.boundaries.len());
    for boundary in &domain.boundaries {
        let mut ring = Vec::with_capacity(boundary.len());
        let mut segments = Vec::with_capacity(boundary.len());
        for &edge in boundary {
            let original = &source.edges[edge.edge_id.0];
            let pcurve = projection
                .project(&original.curve, original.parameter_range, plane)
                .map_err(Error::Projection)?;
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
        .map_err(Error::Domain)?;
    let tolerance = projection
        .parameter_tolerance(plane)
        .map_err(Error::Projection)?;
    let outer = crate::pcurve_domain::connected_parameter_outer_boundary(
        &reference.outer,
        &parameters,
        PCurveDomainOptions {
            tolerance,
            max_depth: 20,
        },
    )
    .map_err(Error::Domain)?;
    let outer = rings.remove(outer);
    Ok(PlanarBRepRegion {
        outer,
        inner: rings,
    })
}
