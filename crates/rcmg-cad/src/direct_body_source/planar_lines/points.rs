//! 同一获证node仅一个world点，原Key优先；不按近点生成身份。
use super::numeric::{scalar, within};
use super::*;
use rcmg_geometry::point_distance::plane_point_interval_f32;
type NodeGeometry<K> = (Vec<XYZ<f32>>, Vec<Option<K>>);
pub(super) fn build<P: Projection>(
    projection: &P,
    graph: &PlanarArrangement<usize>,
    curves: &BTreeMap<usize, [[f32; 2]; 2]>,
    tolerance: f32,
) -> Result<NodeGeometry<P::Key>, Error> {
    let mut points = Vec::with_capacity(graph.nodes.len());
    let mut vertices = Vec::with_capacity(graph.nodes.len());
    for node in &graph.nodes {
        let mut pinned = None;
        for at in &node.outgoing {
            for half in graph
                .atom_sources(*at)
                .ok_or(Error::UnsupportedIntersection)?
            {
                if !matches!(half.parameter_start, 0. | 1.) {
                    continue;
                }
                let source = projection.line(*half.source_id)?;
                let side = usize::from(half.parameter_start == 1.);
                let Some(id) = source.endpoints[side] else {
                    continue;
                };
                let curve = curves
                    .get(half.source_id)
                    .ok_or(Error::UnsupportedIntersection)?;
                if node.point != curve[side] {
                    return Err(Error::UncertifiedJunction);
                }
                if pinned.is_some_and(|previous| previous != id) {
                    return Err(Error::UncertifiedJunction);
                }
                pinned = Some(id);
            }
        }
        let point = if let Some(id) = pinned {
            projection.pinned(id)?.point
        } else {
            let plane = projection.plane();
            plane.origin + plane.u_axis * node.point[0] + plane.v_axis * node.point[1]
        };
        if [point.x, point.y, point.z].iter().any(|x| !x.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        let interval = plane_point_interval_f32(
            projection.plane().origin,
            projection.plane().u_axis,
            projection.plane().v_axis,
            node.point.map(scalar),
        )
        .map_err(|_| Error::UncertifiedJunction)?;
        within(interval, point, tolerance)?;
        points.push(point);
        vertices.push(pinned);
    }
    Ok((points, vertices))
}
