use super::*;
use alloc::collections::BTreeSet;

pub(super) struct Candidate {
    pub topology: BRepTopology,
    pub replacements: Vec<FaceId>,
    pub origins: Vec<Vec<FaceId>>,
}
pub(super) fn finish<E>(
    source: &BRepTopology,
    roots: &[ExactTopologyEntity],
    separators: &[EdgeId],
    prepared: Candidate,
    options: PlanarBRepMergeOptions,
) -> Result<PlanarBRepMergeResult, PlanarBRepMergeError<E>> {
    use PlanarBRepMergeError as Error;
    let Candidate {
        topology: mut candidate,
        replacements,
        origins,
    } = prepared;
    for shell in &mut candidate.shells {
        let mut seen = BTreeSet::new();
        shell.faces = shell
            .faces
            .iter()
            .map(|old| replacements[old.0])
            .filter(|new| seen.insert(*new))
            .collect();
    }
    let mut seen = BTreeSet::new();
    let roots = roots
        .iter()
        .copied()
        .map(|root| match root {
            ExactTopologyEntity::Face(old) => ExactTopologyEntity::Face(replacements[old.0]),
            other => other,
        })
        .filter(|root| match root {
            ExactTopologyEntity::Face(id) => seen.insert(*id),
            _ => true,
        })
        .collect::<Vec<_>>();
    let report = crate::compact_exact_brep_from_roots(
        &mut candidate,
        &roots,
        options.root_policy,
        options.max_entries,
    )
    .map_err(Error::Compaction)?;
    let selected = separators.iter().copied().collect::<BTreeSet<_>>();
    for (i, new) in report.map.edges.iter().enumerate() {
        if new.is_none() && !selected.contains(&EdgeId(i)) {
            return Err(Error::UnselectedEdge(EdgeId(i)));
        }
        if new.is_some() && selected.contains(&EdgeId(i)) {
            return Err(Error::InvalidSelection);
        }
    }
    let mut face_origins = vec![Vec::new(); candidate.faces.len()];
    for (old, new) in report.map.faces.iter().enumerate() {
        if let Some(new) = new {
            face_origins[new.0] = origins[old].clone();
        }
    }
    let mut unchanged = report.map;
    // 新追加表项不属于原输入ID域；旧合面映射保持None，独立多源谱系才表达聚合。
    unchanged.faces.truncate(source.faces.len());
    unchanged.loops.truncate(source.loops.len());
    unchanged.pcurves.truncate(source.pcurves.len());
    Ok(PlanarBRepMergeResult {
        topology: candidate,
        unchanged,
        face_origins,
        roots: report.roots,
    })
}
