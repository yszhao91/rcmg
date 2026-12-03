//! 单一未发布拓扑候选的批切、分面、压实与最终命名；失败不申请持久ID。
use super::*;

pub(in crate::direct_body_source::line) fn apply_with_regions(
    previous: &DirectBodySource,
    prepared: Prepared,
    mut network: Network,
    budget: Budget,
    preserved: &mut identity::Preserved,
    allocator: &mut impl FnMut() -> String,
    partition: impl FnOnce(
        &mut BRepTopology,
        &[EdgeId],
        &SourceEdges,
        &BTreeMap<EdgeId, EdgeId>,
    ) -> Result<RegionPublication, Error>,
) -> Result<DirectBodyLineChange, Error> {
    let mut native = native::prepare(previous, &prepared)?;
    let mut topology = prepared.decoded.topology;
    let old_vertex_count = topology.vertices.len();
    let mut endpoints = network.new_nodes.map(|node| {
        let vertex = network.vertices[node].unwrap_or_else(|| {
            let id = topology.add_vertex(network.points[node]);
            // T交点也可能是新Line端点：批切引用Existing之前就必须有同一原预算。
            topology.vertices[id.0].tolerance = previous.tolerance;
            id
        });
        network.vertices[node] = Some(vertex);
        vertex
    });
    let inserted = topology.add_edge(
        endpoints[0],
        endpoints[1],
        CurveGeometry::Line {
            start: prepared.points[0],
            end: prepared.points[1],
        },
        (0.0, 1.0),
    );
    if inserted.0 != network.new_id {
        return Err(Error::UnsupportedIntersection);
    }
    let mut slots = BTreeMap::new();
    let mut points = Vec::new();
    let mut cuts = Vec::new();
    for (edge, parameters) in network.cuts {
        let mut planned = Vec::with_capacity(parameters.len());
        for (parameter, node) in parameters {
            let vertex = match network.vertices[node] {
                Some(vertex) => EdgeSplitVertex::Existing(vertex),
                None => EdgeSplitVertex::New(*slots.entry(node).or_insert_with(|| {
                    let slot = points.len();
                    points.push(network.points[node]);
                    slot
                })),
            };
            planned.push(EdgeSplitVertexPoint { parameter, vertex });
        }
        cuts.push((EdgeId(edge), planned));
    }
    let requests = cuts
        .iter()
        .map(|(edge, points)| EdgeSplitRequest {
            edge: *edge,
            points,
        })
        .collect::<Vec<_>>();
    let split = split::apply(
        &mut topology,
        &requests,
        &points,
        previous.tolerance,
        budget,
        network.length_policy,
    )?;
    for (node, slot) in slots {
        network.vertices[node] = Some(
            *split
                .new_vertices
                .get(slot)
                .ok_or(Error::UncertifiedJunction)?,
        );
    }
    let mut inserted_edges = vec![inserted];
    let mut changed = Vec::new();
    let mut mappings = SourceEdges::new();
    for mapping in split.mappings {
        mappings.insert(mapping.source, mapping.split.edges.clone());
        if mapping.source == inserted {
            inserted_edges = mapping.split.edges;
        } else {
            // 第一子边保原稠密槽，不等于保原完整边的持久身份。
            preserved.remove(&(Kind::Edge, mapping.source.0));
            changed.push((mapping.source, mapping.split.edges));
        }
    }
    let aliases = aliases::prepare(
        &topology,
        &network.aliases,
        EdgeId(network.new_id),
        &mappings,
        &mut inserted_edges,
    )?;
    native::after_split(
        &mut native,
        &topology,
        &mappings,
        &network.vertices,
        &network.uvs,
    )?;
    // 所有分面仍在同一份未发布候选上完成；失败不申请持久ID。
    let publication = partition(&mut topology, &inserted_edges, &mappings, &aliases)?;
    if !aliases.is_empty() && publication.seeds.is_none() {
        return Err(Error::UncertifiedJunction);
    }
    let mut face_changes = publication.changes;
    let mut shell_changes = publication.shell_changes;
    let mut primary_face = publication.primary_face;
    for (old, _) in &face_changes {
        preserved.remove(&(Kind::Face, old.0));
    }
    for old in publication.retired_loops {
        preserved.remove(&(Kind::Loop, old.0));
    }
    if let Some(roots) = publication.seeds {
        aliases::validate_retirement(&topology, &roots, &aliases)?;
        // TX只细分原Loop中的EdgeUse，原闭环身份仍存续；真正退役Loop由seed压实map移除。
        let compact = rcmg_topo::compact_exact_brep_from_seeds(
            &mut topology,
            &roots,
            rcmg_topo::exact_validation::ExactBRepRootPolicy::AllowClosedShellRoots,
            budget.max_source_elements,
        )
        .map_err(|error| match error {
            rcmg_topo::ExactCompactionError::Budget => Error::Budget,
            _ => Error::RegionClassification("compact.seeds: 区域seed压实未获资格"),
        })?;
        // 临时pending重复child必须确实退出最终表；其native草稿由同一map删除。
        if aliases.iter().any(|(retired, retained)| {
            compact
                .map
                .edges
                .get(retired.0)
                .copied()
                .flatten()
                .is_some()
                || compact
                    .map
                    .edges
                    .get(retained.0)
                    .copied()
                    .flatten()
                    .is_none()
        }) {
            return Err(Error::UncertifiedJunction);
        }
        *preserved = identity::remap_preserved(preserved, &compact.map)?;
        if let Some(plan) = &mut native {
            identity::native_plan::remap(&mut plan.drafts, &compact.map);
        }
        receipts::remap_shells(&mut shell_changes, &compact.map)?;
        primary_face =
            primary_face
                .map(|id| {
                    compact.map.faces.get(id.0).copied().flatten().ok_or(
                        Error::RegionClassification("compact.primary_face: 主Face压实映射丢失"),
                    )
                })
                .transpose()?;
        for id in &mut endpoints {
            *id = compact
                .map
                .vertices
                .get(id.0)
                .copied()
                .flatten()
                .ok_or(Error::UncertifiedJunction)?;
        }
        for id in &mut inserted_edges {
            *id = compact
                .map
                .edges
                .get(id.0)
                .copied()
                .flatten()
                .ok_or(Error::UncertifiedJunction)?;
        }
        for (_, children) in &mut changed {
            for id in children {
                *id = compact
                    .map
                    .edges
                    .get(id.0)
                    .copied()
                    .flatten()
                    .ok_or(Error::UncertifiedJunction)?;
            }
        }
        for (_, children) in &mut face_changes {
            for id in children {
                *id = compact
                    .map
                    .faces
                    .get(id.0)
                    .copied()
                    .flatten()
                    .ok_or(Error::UncertifiedJunction)?;
            }
        }
    }
    // 显式v2/v3来源允许独立闭Shell；几何/流形仍走下方原完整validator。
    let roots = rcmg_topo::exact_validation::infer_exact_brep_roots_with_policy(
        &topology,
        rcmg_topo::exact_validation::ExactBRepRootPolicy::AllowClosedShellRoots,
    )
    .map_err(SourceError::Roots)?;
    input::check_output_budget(&topology, roots.roots().len(), previous, budget)?;
    // 新点按本次原source长度预算发布；旧Vertex的精度与稳定身份逐位保持。
    for vertex in topology.vertices.iter_mut().skip(old_vertex_count) {
        vertex.tolerance = previous.tolerance;
    }
    // identity编码会先申请持久ID；先走原同一validator，所有几何/根错误不消费allocator。
    if crate::direct_body_source::direct_body_source_version_capabilities(previous.version)?
        .analytic_curves
    {
        validate::analytic_with_roots(&topology, previous.tolerance, &roots)?;
    } else {
        validate::with_roots(&topology, previous.tolerance, &roots)?;
    }
    let next = if let Some(plan) = native {
        native::encode(
            plan,
            previous,
            &topology,
            roots.roots(),
            preserved,
            budget,
            allocator,
        )?
    } else {
        identity::encode_with_roots(previous, &topology, roots.roots(), preserved, allocator)?
    };
    let modified = receipts::modified(previous, &next, changed, face_changes, shell_changes);
    let evolution = identity::evolution(previous, &next, modified);
    let endpoint_vertices = endpoints.map(|id| next.vertices[id.0].id.clone());
    Ok(DirectBodyLineChange {
        endpoint_vertices,
        inserted_edges: inserted_edges
            .into_iter()
            .map(|edge| next.edges[edge.0].id.clone())
            .collect(),
        primary_face: primary_face.map(|id| next.faces[id.0].id.clone()),
        source: next,
        evolution,
    })
}
