//! 原拉伸provenance到外部稳定引用的确证投影；禁止空间相似性重命名。

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec,
    vec::Vec,
};

use super::{index, types::*};
use crate::ExactExtrudeResult;

pub(super) fn from_extrusion(
    previous: &DirectBodySource,
    next: &DirectBodySource,
    result: &ExactExtrudeResult,
    start_vertices: &BTreeMap<String, String>,
) -> DirectBodyEvolution {
    use DirectBodyElementKind::*;
    let mut modified = BTreeMap::<DirectBodyElementRef, BTreeSet<DirectBodyElementRef>>::new();
    let mut add = |kind, source: &str, results: Vec<&str>| {
        modified
            .entry(reference(kind, source))
            .or_default()
            .extend(results.into_iter().map(|id| reference(kind, id)));
    };
    for region in &result.regions {
        add(
            Face,
            &region.source_name,
            vec![
                &next.faces[region.base_face.0].id,
                &next.faces[region.top_face.0].id,
            ],
        );
    }
    for edge in &result.edges {
        add(
            Edge,
            &edge.source_name,
            vec![
                &next.edges[edge.base_edge.0].id,
                &next.edges[edge.top_edge.0].id,
            ],
        );
        if let Some(vertex) = start_vertices.get(&edge.source_name) {
            add(
                Vertex,
                vertex,
                vec![
                    &next.vertices[edge.base_start_vertex.0].id,
                    &next.vertices[edge.top_start_vertex.0].id,
                ],
            );
        }
    }
    for item in &result.loops {
        add(
            Loop,
            &item.source_name,
            vec![
                &next.loops[item.base_loop.0].id,
                &next.loops[item.top_loop.0].id,
            ],
        );
    }
    if let ([previous_shell], [region]) = (previous.shells.as_slice(), result.regions.as_slice()) {
        add(
            Shell,
            &previous_shell.id,
            vec![&next.shells[region.shell.0].id],
        );
    }
    let accounted_sources = modified.keys().cloned().collect::<BTreeSet<_>>();
    let accounted_results = modified
        .values()
        .flat_map(|items| items.iter().cloned())
        .collect::<BTreeSet<_>>();
    DirectBodyEvolution {
        modified: modified
            .into_iter()
            .map(|(source, results)| DirectBodyElementEvolution {
                source,
                results: results.into_iter().collect(),
            })
            .collect(),
        deleted: index::elements(previous)
            .into_iter()
            .filter(|source| !accounted_sources.contains(source))
            .collect(),
        generated: index::elements(next)
            .into_iter()
            .filter(|source| !accounted_results.contains(source))
            .collect(),
    }
}

impl DirectBodyEvolution {
    /// 只按记录的稳定身份解析；分裂为多个结果时明确返回歧义。
    pub fn resolve(&self, source: &DirectBodyElementRef) -> DirectBodyReferenceResolution {
        let was_modified = self.modified.iter().any(|item| item.source == *source);
        let results = self
            .modified
            .iter()
            .filter(|item| item.source == *source)
            .flat_map(|item| item.results.iter().cloned())
            .collect::<BTreeSet<_>>();
        match results.len() {
            0 if was_modified || self.deleted.contains(source) => {
                DirectBodyReferenceResolution::Deleted
            }
            0 => DirectBodyReferenceResolution::Unchanged,
            1 => DirectBodyReferenceResolution::Replaced(
                results.into_iter().next().expect("已知一个结果"),
            ),
            _ => DirectBodyReferenceResolution::Ambiguous(results.into_iter().collect()),
        }
    }
}

fn reference(kind: DirectBodyElementKind, id: &str) -> DirectBodyElementRef {
    DirectBodyElementRef {
        kind,
        id: id.into(),
    }
}
