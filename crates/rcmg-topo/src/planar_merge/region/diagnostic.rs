//! 聚面实际失败的有限上下文；保留错误，不改变原参数域资格。
use super::*;
#[cfg(feature = "std")]
use crate::ParametricCurve2D;

pub(super) fn domain_failure(
    stage: &str,
    source: &BRepTopology,
    domain: &crate::BRepErasedFaceDomain,
    parameters: &[ExactParameterLoop],
    reference: Option<(&ExactParameterLoop, f32)>,
    error: &crate::PCurveDomainError,
) {
    #[cfg(feature = "std")]
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
        let sources = domain
            .sources
            .iter()
            .take(8)
            .map(|id| {
                let face = &source.faces[id.0];
                (
                    *id,
                    face.outer_loop,
                    source.loops[face.outer_loop.0].edges.len(),
                )
            })
            .collect::<Vec<_>>();
        let areas = reference.map(|(_, tolerance)| {
            let options = PCurveDomainOptions {
                tolerance,
                max_depth: 20,
            };
            parameters
                .iter()
                .take(8)
                .map(|ring| {
                    (
                        ring.segments.len(),
                        ring.signed_area_expansion(options)
                            .map(|area| (area.sign(), area.estimate())),
                    )
                })
                .collect::<Vec<_>>()
        });
        let reference_area = reference.map(|(ring, tolerance)| {
            ring.signed_area_expansion(PCurveDomainOptions {
                tolerance,
                max_depth: 20,
            })
            .map(|area| (area.sign(), area.estimate()))
        });
        eprintln!(
            "RCMG planar merge domain failure: stage={stage}, error={error:?}, sources={sources:?}, boundary_count={}, first_areas={areas:?}, reference_area={reference_area:?}",
            parameters.len()
        );
        if let Some((_, tolerance)) = reference {
            let options = PCurveDomainOptions {
                tolerance,
                max_depth: 20,
            };
            for (index, ring) in parameters.iter().enumerate().take(8) {
                if ring
                    .signed_area_expansion(options)
                    .is_ok_and(|area| area.sign() == 0)
                {
                    eprintln!(
                        "RCMG planar zero-area boundary: index={index}, edges={:?}",
                        domain.boundaries[index]
                    );
                    for (segment, occurrence) in
                        ring.segments.iter().zip(&domain.boundaries[index]).take(8)
                    {
                        let edge = &source.edges[occurrence.edge_id.0];
                        let start = &source.vertices[edge.start_vertex.0];
                        let end = &source.vertices[edge.end_vertex.0];
                        eprintln!(
                            "RCMG planar zero-area edge: id={:?}, degenerate={}, vertex_ids=({:?},{:?}), points=({:?},{:?}), tolerances=({:?},{:?})",
                            edge.id,
                            edge.degenerate,
                            start.id,
                            end.id,
                            start.point,
                            end.point,
                            start.tolerance,
                            end.tolerance
                        );
                        let samples = [0.0, 0.25, 0.5, 0.75, 1.0].map(|s| {
                            segment.curve.evaluate(
                                segment.parameter_range.0
                                    + (segment.parameter_range.1 - segment.parameter_range.0) * s,
                            )
                        });
                        eprintln!(
                            "RCMG planar zero-area segment: range={:?}, reversed={}, samples={samples:?}",
                            segment.parameter_range, segment.reversed
                        );
                        match &segment.curve {
                            ParametricCurve2D::Line { .. }
                            | ParametricCurve2D::CircularArc { .. }
                            | ParametricCurve2D::EllipseArc { .. } => {
                                eprintln!("RCMG planar zero-area analytic: {:?}", segment.curve)
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    #[cfg(not(feature = "std"))]
    let _ = (stage, source, domain, parameters, reference, error);
}
