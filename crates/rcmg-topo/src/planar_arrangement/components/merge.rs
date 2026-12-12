//! 原组件合并正文与同源稀疏谱系索引迁移；不重新构图。
use super::*;
pub(in crate::planar_arrangement) fn merge<I, C, P>(
    components: &[PlanarComponent<I>],
    records: &PlanarIntersectionRecords<I>,
    curves: &BTreeMap<I, C>,
    options: PlanarArrangementOptions,
    connections: &P,
) -> PlanarArrangement<I>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    let mut merged = PlanarArrangement::<I>::default();
    // max_ports的单位是来源端口出现，不是有向half数；物理half由调用方原独立预算负责。
    // 原Point早门保留，Records在写入前计2N+2*hits；这里只审核新增canonical共享存储。
    if P::CERTIFIED_LINES {
        let shared = components.iter().try_fold(0usize, |sum, part| {
            part.arrangement
                .shared_source_spans
                .iter()
                .try_fold(sum, |n, (&key, rows)| {
                    let edge = part.arrangement.half_edges.get(key)?;
                    if key != key.min(edge.twin) || part.arrangement.atom_sources(key).is_none() {
                        return None;
                    }
                    n.checked_add(rows.len())
                })
        });
        if shared.is_none_or(|count| count > connections.max_ports()) {
            merged
                .diagnostics
                .push(super::super::diagnostic::PlanarDiagnostic::error(
                    super::super::diagnostic::PlanarDiagnosticCode::UncertifiedInterval,
                    "认证Line共享来源组件的存储条目超预算或canonical索引无效",
                    Vec::new(),
                    None,
                ));
            return merged;
        }
    }
    if P::CERTIFIED_LINES {
        let mut locations = BTreeSet::new();
        for component in components {
            for node in &component.arrangement.nodes {
                let bits = node.point.map(|v| if v == 0. { 0 } else { v.to_bits() });
                if !locations.insert(bits) {
                    merged
                        .diagnostics
                        .push(super::super::diagnostic::PlanarDiagnostic::error(
                            super::super::diagnostic::PlanarDiagnosticCode::UncertifiedInterval,
                            "不同认证组件的原事件无法保持不同UV嵌入",
                            Vec::new(),
                            None,
                        ));
                    return merged;
                }
            }
        }
    }
    for component in components {
        let node_offset = merged.nodes.len();
        let edge_offset = merged.half_edges.len();
        let cycle_offset = merged.cycles.len();
        let prefix = component
            .sources
            .iter()
            .next()
            .map(ToString::to_string)
            .unwrap_or_else(|| "empty".to_string());
        merged
            .nodes
            .extend(component.arrangement.nodes.iter().cloned().map(|mut node| {
                node.id = format!("{prefix}/{}", node.id);
                for edge in &mut node.outgoing {
                    *edge += edge_offset;
                }
                node
            }));
        merged
            .half_edges
            .extend(
                component
                    .arrangement
                    .half_edges
                    .iter()
                    .cloned()
                    .map(|mut edge| {
                        edge.id = format!("{prefix}/{}", edge.id);
                        edge.origin += node_offset;
                        edge.target += node_offset;
                        edge.twin += edge_offset;
                        edge.next = edge.next.map(|value| value + edge_offset);
                        edge.previous = edge.previous.map(|value| value + edge_offset);
                        edge.cycle = edge.cycle.map(|value| value + cycle_offset);
                        edge.face = None;
                        edge
                    }),
            );
        for (&key, rows) in &component.arrangement.shared_source_spans {
            let Some(shifted) = key.checked_add(edge_offset) else {
                merged
                    .diagnostics
                    .push(super::super::diagnostic::PlanarDiagnostic::error(
                        super::super::diagnostic::PlanarDiagnosticCode::UncertifiedInterval,
                        "共享来源canonical half索引合并溢出",
                        Vec::new(),
                        None,
                    ));
                return merged;
            };
            merged.shared_source_spans.insert(shifted, rows.clone());
        }
        merged.cycles.extend(
            component
                .arrangement
                .cycles
                .iter()
                .cloned()
                .map(|mut cycle| {
                    for node in &mut cycle.node_ids {
                        *node += node_offset;
                    }
                    for edge in &mut cycle.half_edge_ids {
                        *edge += edge_offset;
                    }
                    cycle.face = None;
                    cycle
                }),
        );
        merged.open_components += component.arrangement.open_components;
        merged.diagnostics.extend(
            component
                .arrangement
                .diagnostics
                .iter()
                .filter(|d| {
                    d.code != super::super::diagnostic::PlanarDiagnosticCode::IntersectionQuery
                })
                .cloned(),
        );
    }
    // 节点、半边和周期按连通分量增量复用；面包含关系必须在全部周期上统一组装，
    // 否则互不相交的嵌套闭环会丢失孔环并产生重叠区域。
    let inputs = curves
        .iter()
        .map(|(source_id, curve)| PlanarCurveInput {
            source_id: source_id.clone(),
            curve: curve.clone(),
        })
        .collect::<Vec<_>>();
    super::super::intersections::append_query_coverage(&inputs, records, &mut merged.diagnostics);
    assemble_faces(&inputs, &mut merged, options.tolerance.max(1.0e-7));
    merged
}
