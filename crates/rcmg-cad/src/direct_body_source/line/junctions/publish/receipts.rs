//! 原稳定名演化和公共压实映射的薄投影，不另实现几何或拓扑算法。
use super::*;
use crate::direct_body_source::{DirectBodyElementEvolution, DirectBodyElementRef};
pub(super) fn remap_shells(
    changes: &mut [(ShellId, Vec<ShellId>)],
    map: &rcmg_topo::ExactCompactionMap,
) -> Result<(), Error> {
    for (_, results) in changes {
        for shell in results {
            *shell =
                map.shells
                    .get(shell.0)
                    .copied()
                    .flatten()
                    .ok_or(Error::RegionClassification(
                        "compact.shell: Shell压实映射丢失",
                    ))?;
        }
    }
    Ok(())
}
pub(super) fn modified(
    previous: &DirectBodySource,
    next: &DirectBodySource,
    edges: Vec<(EdgeId, Vec<EdgeId>)>,
    faces: Vec<(FaceId, Vec<FaceId>)>,
    shells: Vec<(ShellId, Vec<ShellId>)>,
) -> Vec<DirectBodyElementEvolution> {
    let mut modified = Vec::new();
    for (old, children) in edges {
        modified.push(entry(
            Kind::Edge,
            previous.edges[old.0].id.clone(),
            children.into_iter().map(|id| next.edges[id.0].id.clone()),
        ));
    }
    for (old, children) in faces {
        modified.push(entry(
            Kind::Face,
            previous.faces[old.0].id.clone(),
            children.into_iter().map(|id| next.faces[id.0].id.clone()),
        ));
    }
    for (old, children) in shells {
        modified.push(entry(
            Kind::Shell,
            previous.shells[old.0].id.clone(),
            children.into_iter().map(|id| next.shells[id.0].id.clone()),
        ));
    }
    modified
}
fn entry(
    kind: Kind,
    id: String,
    results: impl Iterator<Item = String>,
) -> DirectBodyElementEvolution {
    DirectBodyElementEvolution {
        source: DirectBodyElementRef { kind, id },
        results: results
            .map(|id| DirectBodyElementRef { kind, id })
            .collect(),
    }
}
