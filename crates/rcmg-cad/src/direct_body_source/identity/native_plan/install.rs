//! 完整计划通过数值/预算后，沿本次稳定表把稠密映射发布成v4三表。
use super::*;
use crate::direct_body_source::index;

pub(in crate::direct_body_source) fn install(
    previous: &DirectBodySource,
    next: &mut DirectBodySource,
    plans: &[Draft],
    allocate: &mut impl FnMut() -> String,
) -> Result<(), Error> {
    let mut used = index::all_ids(previous)
        .chain(index::all_ids(next))
        .map(String::from)
        .collect::<BTreeSet<_>>();
    let old = previous
        .plane_supports
        .iter()
        .flatten()
        .map(|s| (native_plane_key(s.plane), s.id.as_str()))
        .collect::<BTreeMap<_, _>>();
    let mut supports = Vec::with_capacity(plans.len());
    let mut vertices = Vec::new();
    let mut edges = Vec::new();
    for plan in plans {
        let id = if let Some(id) = old.get(&native_plane_key(plan.plane)) {
            String::from(*id)
        } else {
            index::allocate_one(allocate, &mut used)?
        };
        supports.push(DirectBodyPlaneSupport {
            id: id.clone(),
            plane: plan.plane,
        });
        for &(vertex, uv) in &plan.vertices {
            vertices.push(DirectBodyPlanarVertexParameter {
                vertex_id: next.vertices.get(vertex.0).ok_or(invalid())?.id.clone(),
                plane_id: id.clone(),
                uv,
            });
        }
        for (edge, curve) in &plan.edges {
            let source = next.edges.get(edge.0).ok_or(invalid())?;
            let ParametricCurve2D::Line { origin, direction } = curve else {
                return Err(invalid());
            };
            edges.push(DirectBodyPlanarEdgeParameter {
                edge_id: source.id.clone(),
                plane_id: id.clone(),
                parameter_range: source.parameter_range,
                geometry: DirectBodyPCurveGeometry::Line {
                    origin: *origin,
                    direction: *direction,
                },
            });
        }
    }
    next.version = NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION;
    next.analytic_curves.get_or_insert_with(Vec::new);
    next.plane_supports = Some(supports);
    next.planar_vertex_parameters = Some(vertices);
    next.planar_edge_parameters = Some(edges);
    // 真实数值核已在持久ID前消费同一计划；最终reader只核本次稳定映射与wire合同。
    next.to_brep()?;
    Ok(())
}
