//! 输入引用只声明真实来源；原公共参数投影/trim和残差重新核验，不从命中折线猜native。
use super::*;
use crate::direct_body_source::{DirectBodyElementKind as Kind, index};
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
use rcmg_topo::{EdgeId, FaceId};

pub(super) fn prepare(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    request: &DirectBodySpatialLineRequest<'_>,
) -> Result<Endpoints, Error> {
    let mut result = Endpoints {
        points: request.points.map(|p| XYZ::new(p[0], p[1], p[2])),
        vertices: [None; 2],
        native: [None; 2],
        domains: alloc::collections::BTreeMap::new(),
    };
    for (side, reference) in request.endpoint_references.iter().enumerate() {
        let parameter = request.endpoint_parameters[side];
        let Some(reference) = reference else {
            if parameter.is_some() {
                return Err(Error::UncertifiedJunction);
            }
            continue;
        };
        let at = index::locate(&decoded.index, &reference.id, reference.kind)?;
        let point = result.points[side];
        match reference.kind {
            Kind::Vertex => {
                if parameter.is_some() {
                    return Err(Error::UncertifiedJunction);
                }
                let old = decoded.topology.vertices[at].point;
                if old != point {
                    return Err(Error::UncertifiedJunction);
                }
                // 保旧Vertex的原位型；不同Key不能通过近邻替换。
                result.points[side] = old;
                result.vertices[side] = Some(VertexId(at));
            }
            Kind::Edge => {
                let edge = &decoded.topology.edges[at];
                let native = match parameter {
                    Some(DirectBodySpatialLineParameter::Edge(t))
                        if t.is_finite()
                            && t >= edge.parameter_range.0
                            && t <= edge.parameter_range.1 =>
                    {
                        t
                    }
                    Some(_) => return Err(Error::UncertifiedJunction),
                    None => {
                        rcmg_topo::project_point_to_brep_edge(
                            &decoded.topology,
                            EdgeId(at),
                            point,
                            rcmg_topo::EdgeProjectionOptions {
                                geometric_tolerance: source.tolerance,
                                ..Default::default()
                            },
                        )
                        .map_err(|_| Error::UncertifiedJunction)?
                        .parameter
                    }
                };
                within(
                    point,
                    rcmg_topo::evaluate_curve(&edge.curve, native),
                    source.tolerance,
                )?;
                result.native[side] = Some(NativePoint::Edge(EdgeId(at), native));
                // native RN近端不授权吞Key；须原参数端点与stored点同时一致。
                for (t, vertex) in [
                    (edge.parameter_range.0, edge.start_vertex),
                    (edge.parameter_range.1, edge.end_vertex),
                ] {
                    if decoded.topology.vertices[vertex.0].point == point {
                        if native != t {
                            return Err(Error::UncertifiedJunction);
                        }
                        result.vertices[side] = Some(vertex);
                    }
                }
            }
            Kind::Face => {
                let hint = match parameter {
                    Some(DirectBodySpatialLineParameter::Face(uv)) => Some(uv),
                    Some(_) => return Err(Error::UncertifiedJunction),
                    None => None,
                };
                let uv = super::face_point::prepare(
                    source,
                    decoded,
                    &mut result.domains,
                    FaceId(at),
                    point,
                    hint,
                )?
                .ok_or(Error::UncertifiedJunction)?;
                result.native[side] = Some(NativePoint::Face(FaceId(at), uv));
            }
            _ => return Err(Error::UncertifiedJunction),
        }
    }
    Ok(result)
}
fn within(a: XYZ<f32>, b: XYZ<f32>, tolerance: f32) -> Result<(), Error> {
    if matches!(
        classify_point_distance_f32(a, b, tolerance),
        Ok(PointDistanceRelation::Within)
    ) {
        Ok(())
    } else {
        Err(Error::UncertifiedJunction)
    }
}
