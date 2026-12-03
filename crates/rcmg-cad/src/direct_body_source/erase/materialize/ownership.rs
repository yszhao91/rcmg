//! 原壳连通结果和明确作者根；未选开放线/孤立点不因清理被丢弃。
use super::super::super::{DirectBodyEdgeGeometry, DirectBodyFaceSurface, DirectBodyShell};
use super::*;

pub(super) fn apply(
    previous: &DirectBodySource,
    plan: &Plan,
    trial: &mut Trial,
) -> Result<(), Error> {
    let mut shells = Vec::new();
    let mut intact_closed = BTreeSet::new();
    let touched = plan
        .topology
        .invalid_faces
        .iter()
        .chain(
            plan.topology
                .merged_domains
                .iter()
                .flat_map(|d| d.sources.iter()),
        )
        .map(|f| previous.faces[f.0].id.as_str())
        .collect::<BTreeSet<_>>();
    for item in &plan.topology.shells {
        let old = &previous.shells[item.source.0];
        // 散线擦除不能顺便规范化未触壳的closed声明（原合同允许false但实际闭合的Warning）。
        if old.faces.iter().all(|f| !touched.contains(f.as_str())) {
            shells.push(old.clone());
            if old.closed {
                intact_closed.insert(old.id.clone());
            }
            continue;
        }
        for (faces, closed) in &item.components {
            let split = item.components.len() != 1;
            let id = if split {
                trial.names.fresh()
            } else {
                old.id.clone()
            };
            let face_ids = faces
                .iter()
                .map(|f| {
                    trial
                        .representatives
                        .get(&f.0)
                        .cloned()
                        .unwrap_or_else(|| previous.faces[f.0].id.clone())
                })
                .collect();
            shells.push(DirectBodyShell {
                id: id.clone(),
                faces: face_ids,
                closed: *closed,
            });
            if !split && *closed {
                intact_closed.insert(old.id.clone());
            }
            if split {
                trial.relates(
                    Ref {
                        kind: Kind::Shell,
                        id: old.id.clone(),
                    },
                    Ref {
                        kind: Kind::Shell,
                        id,
                    },
                );
            }
        }
    }
    trial.source.shells = shells;
    trial.source.solids.retain(|solid| {
        core::iter::once(&solid.outer_shell)
            .chain(solid.inner_shells.iter())
            .all(|s| intact_closed.contains(s))
    });
    let used_loops = trial
        .source
        .faces
        .iter()
        .flat_map(|f| core::iter::once(&f.outer_loop).chain(f.inner_loops.iter()))
        .cloned()
        .collect::<BTreeSet<_>>();
    let rooted_loops = plan
        .decoded
        .roots
        .iter()
        .filter_map(|root| match root {
            rcmg_topo::ExactTopologyEntity::Loop(l) => Some(previous.loops[l.0].id.clone()),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    trial.source.loops.retain(|l| {
        !plan.retired_loops.contains(&l.id)
            && (used_loops.contains(&l.id)
                || (rooted_loops.contains(&l.id)
                    && l.edges.iter().all(|e| !plan.selected.contains(&e.edge_id))))
    });
    trial
        .source
        .edges
        .retain(|e| !plan.selected.contains(&e.id));
    let rooted_vertices = plan
        .decoded
        .roots
        .iter()
        .filter_map(|root| match root {
            rcmg_topo::ExactTopologyEntity::Vertex(v) => Some(previous.vertices[v.0].id.clone()),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    let used_vertices = trial
        .source
        .edges
        .iter()
        .flat_map(|e| [&e.start_vertex, &e.end_vertex])
        .cloned()
        .collect::<BTreeSet<_>>();
    trial.source.vertices.retain(|v| {
        !plan.retired_vertices.contains(&v.id)
            && (used_vertices.contains(&v.id) || rooted_vertices.contains(&v.id))
    });
    if let Some(supports) = &mut trial.source.analytic_curves {
        let used = trial
            .source
            .edges
            .iter()
            .filter_map(|e| match &e.geometry {
                DirectBodyEdgeGeometry::CircularArc { curve_id } => Some(curve_id.clone()),
                _ => None,
            })
            .chain(trial.source.faces.iter().filter_map(|f| match &f.surface {
                DirectBodyFaceSurface::CurveExtrusion { curve_id, .. } => Some(curve_id.clone()),
                _ => None,
            }))
            .collect::<BTreeSet<_>>();
        supports.retain(|s| used.contains(&s.id));
    }
    let capabilities =
        super::super::super::direct_body_source_version_capabilities(previous.version)?;
    // 旧v1擦除仍显式进入roots版；已知v2/v3/v4沿原声明能力和关联，不隐式降级。
    trial.source.version = if capabilities.explicit_roots {
        previous.version
    } else {
        super::super::super::DIRECT_BODY_SOURCE_VERSION
    };
    trial.source.roots = Some(Vec::new());
    Ok(())
}
