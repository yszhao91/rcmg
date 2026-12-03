use super::types::*;
use crate::{BRepTopology, FaceId, OrientedEdge, ShellId};
use BRepEdgeEraseError as Error;
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

pub(super) fn partition(
    t: &BRepTopology,
    reps: &[Option<usize>],
    domains: &[BRepErasedFaceDomain],
) -> Result<Vec<BRepErasedShell>, Error> {
    let changed = domains
        .iter()
        .map(|d| (d.sources[0].0, d))
        .collect::<BTreeMap<_, _>>();
    let edges = |face: usize| -> Vec<OrientedEdge> {
        if let Some(domain) = changed.get(&face) {
            return domain.boundaries.iter().flatten().copied().collect();
        }
        let f = &t.faces[face];
        core::iter::once(f.outer_loop)
            .chain(f.inner_loops.iter().copied())
            .flat_map(|l| t.loops[l.0].edges.iter().copied())
            .collect()
    };
    let mut output = Vec::with_capacity(t.shells.len());
    for (s, shell) in t.shells.iter().enumerate() {
        let faces = shell
            .faces
            .iter()
            .filter_map(|f| reps[f.0])
            .collect::<BTreeSet<_>>();
        let faces = faces.into_iter().map(FaceId).collect::<Vec<_>>();
        let occurrences = faces
            .iter()
            .flat_map(|&face| edges(face.0).into_iter().map(move |edge| (face, edge)));
        // 上游原plan已完成整个源/关联预算；纯分组核不重复收取同一事件预算。
        let components = crate::partition_brep_face_incidence(t, &faces, occurrences, usize::MAX)
            .map_err(|_| Error::InvalidTopology)?
            .into_iter()
            .map(|c| (c.faces, c.closed))
            .collect();
        output.push(BRepErasedShell {
            source: ShellId(s),
            components,
        });
    }
    Ok(output)
}
