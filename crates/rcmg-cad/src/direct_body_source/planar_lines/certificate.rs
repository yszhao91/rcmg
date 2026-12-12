//! 原图的完整Line对覆盖与参数证书；不执行求交搜索、不创建持久索引。
use super::numeric::{scalar, support, within};
use super::*;
use alloc::collections::BTreeSet;
use rcmg_geometry::{
    line_incidence::{
        CertifiedLineIntersection, LineIncidenceExact, certify_line_incidence_exact_f32,
    },
    point_distance::plane_point_interval_f32,
};

pub(in crate::direct_body_source) fn build<P: Projection>(
    projection: &P,
    graph: &PlanarArrangement<usize>,
    curves: &BTreeMap<usize, [[f32; 2]; 2]>,
    budget: Budget,
    tolerance: f32,
) -> Result<Certified<P::Key>, Error> {
    let n = curves.len();
    if n.checked_mul(n)
        .and_then(|n| n.checked_mul(2))
        .is_none_or(|n| n > budget.max_arrangement_half_edges)
    {
        return Err(Error::Budget);
    }
    let (points, vertices) = super::points::build(projection, graph, curves, tolerance)?;
    let mut pairs = BTreeMap::<(usize, usize), Vec<usize>>::new();
    let mut owners = Vec::with_capacity(graph.nodes.len());
    let mut work = 0usize;
    for (node, item) in graph.nodes.iter().enumerate() {
        let mut ids = BTreeSet::new();
        for &half in &item.outgoing {
            for span in graph.atom_sources(half).ok_or(Error::UncertifiedJunction)? {
                ids.insert(*span.source_id);
            }
        }
        let ids = ids.into_iter().collect::<Vec<_>>();
        if ids.len() > 2 && vertices[node].is_none() {
            return Err(Error::UncertifiedJunction);
        }
        for (at, a) in ids.iter().enumerate() {
            for b in ids.iter().skip(at + 1) {
                work = work.checked_add(1).ok_or(Error::Budget)?;
                if work > budget.max_arrangement_half_edges {
                    return Err(Error::Budget);
                }
                pairs.entry((*a, *b)).or_default().push(node);
            }
        }
        owners.push(ids);
    }
    let mut parameters = BTreeMap::new();
    let context = PointContext {
        projection,
        points: &points,
        vertices: &vertices,
        tolerance,
    };
    let ordered = curves.iter().collect::<Vec<_>>();
    for (at, &(a, first)) in ordered.iter().enumerate() {
        for &(b, second) in ordered.iter().skip(at + 1) {
            let (a, b) = (*a, *b);
            let common = pairs.get(&(a, b)).map(Vec::as_slice).unwrap_or(&[]);
            match certify_line_incidence_exact_f32(*first, *second)
                .map_err(|_| Error::UncertifiedJunction)?
            {
                LineIncidenceExact::Disjoint if common.is_empty() => {}
                LineIncidenceExact::Point(evidence) if common.len() == 1 => {
                    context.certify([a, b], &evidence, common[0], &mut parameters)?;
                }
                LineIncidenceExact::Overlap(overlap) if projection.overlap_allowed(a, b) => {
                    // 两端是两个独立事件；按双方source端口绑定node，UV只作后验，不能充当身份键。
                    for evidence in overlap
                        .into_ends()
                        .map_err(|_| Error::UncertifiedJunction)?
                    {
                        let wanted = [
                            evidence
                                .round_parameter(0, [0., 1.])
                                .map_err(|_| Error::UncertifiedJunction)?,
                            evidence
                                .round_parameter(1, [0., 1.])
                                .map_err(|_| Error::UncertifiedJunction)?,
                        ];
                        let mut bound_node = None;
                        for &node in common {
                            if matches_end_ports(graph, node, [a, b], wanted)?
                                && bound_node.replace(node).is_some()
                            {
                                return Err(Error::UncertifiedJunction);
                            }
                        }
                        let node = bound_node.ok_or(Error::UncertifiedJunction)?;
                        let uv = evidence
                            .round_point()
                            .map_err(|_| Error::UncertifiedJunction)?;
                        if graph.nodes[node].point != uv {
                            return Err(Error::UncertifiedJunction);
                        }
                        context.certify([a, b], &evidence, node, &mut parameters)?;
                    }
                    // 共享区间的额外节点必须还有其它Point/原端点证据；下方每span参数覆盖核验。
                }
                LineIncidenceExact::Overlap(_) => return Err(Error::UnsupportedIntersection),
                _ => return Err(Error::UncertifiedJunction),
            }
        }
    }
    // 没有其它来源相交的节点必须是该原曲线真实端点；不能凭近邻生成一个新切点。
    for (node, ids) in owners.iter().enumerate() {
        if ids.len() != 1 {
            continue;
        }
        let id = ids[0];
        let curve = curves.get(&id).ok_or(Error::UnsupportedIntersection)?;
        let alpha = if graph.nodes[node].point == curve[0] {
            0.
        } else if graph.nodes[node].point == curve[1] {
            1.
        } else {
            return Err(Error::UncertifiedJunction);
        };
        let parameter = support(
            projection,
            id,
            scalar(alpha),
            |_| Err(Error::UncertifiedJunction),
            points[node],
            vertices[node],
            tolerance,
        )?;
        parameters.insert((id, node), parameter);
    }
    Ok(Certified {
        points,
        vertices,
        parameters,
    })
}

// 同一原证书借用上下文，不持有另一份点/拓扑，不生成新的求交算法。
struct PointContext<'a, P: Projection> {
    projection: &'a P,
    points: &'a [XYZ<f32>],
    vertices: &'a [Option<P::Key>],
    tolerance: f32,
}
impl<P: Projection> PointContext<'_, P> {
    fn certify(
        &self,
        ids: [usize; 2],
        evidence: &CertifiedLineIntersection,
        node: usize,
        parameters: &mut BTreeMap<(usize, usize), f32>,
    ) -> Result<(), Error> {
        let world = plane_point_interval_f32(
            self.projection.plane().origin,
            self.projection.plane().u_axis,
            self.projection.plane().v_axis,
            evidence.point_bounds(),
        )
        .map_err(|_| Error::UncertifiedJunction)?;
        within(world, self.points[node], self.tolerance)?;
        let bounds = evidence.parameter_bounds();
        for (side, id) in ids.into_iter().enumerate() {
            let alpha = bounds[side];
            let source = self.projection.line(id)?;
            if let Some(key) = self.vertices[node] {
                let expected = source
                    .endpoints
                    .iter()
                    .position(|value| *value == Some(key));
                if let Some(side) = expected {
                    let expected = side as f64;
                    if alpha.lower() != expected || alpha.upper() != expected {
                        return Err(Error::UncertifiedJunction);
                    }
                }
            }
            let parameter = support(
                self.projection,
                id,
                alpha,
                |range| {
                    evidence
                        .round_parameter(side, range)
                        .map_err(|_| Error::UncertifiedJunction)
                },
                self.points[node],
                self.vertices[node],
                self.tolerance,
            )?;
            if parameters
                .insert((id, node), parameter)
                .is_some_and(|old| old.to_bits() != parameter.to_bits())
            {
                return Err(Error::UncertifiedJunction);
            }
        }
        Ok(())
    }
}

// 原Graph端口与同一次end证书的双侧RN参数对应；不重新求交，不按坐标或容差找点。
fn matches_end_ports(
    graph: &PlanarArrangement<usize>,
    node: usize,
    sources: [usize; 2],
    wanted: [f32; 2],
) -> Result<bool, Error> {
    let mut seen = [false; 2];
    let item = graph.nodes.get(node).ok_or(Error::UncertifiedJunction)?;
    for &half in &item.outgoing {
        if graph
            .half_edges
            .get(half)
            .is_none_or(|edge| edge.origin != node)
        {
            return Err(Error::UncertifiedJunction);
        }
        for span in graph.atom_sources(half).ok_or(Error::UncertifiedJunction)? {
            for (side, source) in sources.iter().enumerate() {
                if span.source_id == source {
                    if span.parameter_start != wanted[side] {
                        return Ok(false);
                    }
                    seen[side] = true;
                }
            }
        }
    }
    Ok(seen.into_iter().all(|present| present))
}
