//! 真实全部存续Face的Edge-incidence容器归属；不只为新void区域分壳。
use super::*;
use alloc::collections::{BTreeMap, BTreeSet};
use rcmg_topo::{
    BRepTopology, ExactTopologyEntity as E, OrientedEdge, ShellId, partition_brep_face_incidence,
};
mod assignment;
pub(super) struct Ownership {
    pub seeds: Vec<E>,
    pub shell_changes: Vec<(ShellId, Vec<ShellId>)>,
}
pub(super) fn seeds(
    t: &mut BRepTopology,
    previous_faces: &[FaceId],
    outputs: &[(FaceId, Option<FaceId>)],
    original_roots: &[E],
    aliases: &BTreeMap<rcmg_topo::EdgeId, rcmg_topo::EdgeId>,
    budget: Budget,
) -> Result<Ownership, Error> {
    let selected = previous_faces.iter().copied().collect::<BTreeSet<_>>();
    let original_faces = t.faces.len();
    // outputs之外的候选Face是被材料/void政策明确排除的临时区域，不能被seed复活。
    let generated = outputs.iter().map(|(f, _)| *f).collect::<BTreeSet<_>>();
    let mut replaced = BTreeMap::<FaceId, Vec<FaceId>>::new();
    for &(new, parent) in outputs {
        if let Some(old) = parent {
            replaced.entry(old).or_default().push(new);
        }
    }
    let old_shells = t.shells.clone();
    let mut faces = BTreeSet::new();
    let mut members = Vec::with_capacity(old_shells.len());
    for shell in &old_shells {
        let mut current = BTreeSet::new();
        for &face in &shell.faces {
            if selected.contains(&face) {
                current.extend(replaced.get(&face).into_iter().flatten().copied());
            } else {
                current.insert(face);
            }
        }
        if current.is_empty() {
            return Err(Error::RegionClassification(
                "ownership.empty_shell: 材料替换后原Shell没有Face",
            ));
        }
        faces.extend(current.iter().copied());
        members.push(current);
    }
    for &root in original_roots {
        if let E::Face(face) = root {
            if selected.contains(&face) {
                faces.extend(replaced.get(&face).into_iter().flatten().copied());
            } else {
                faces.insert(face);
            }
        }
    }
    faces.extend(generated);
    let faces = faces.into_iter().collect::<Vec<_>>();
    if faces.iter().any(|f| f.0 >= original_faces) {
        return Err(Error::RegionClassification(
            "ownership.face_index: 存续Face超出本次拓扑表",
        ));
    }
    let groups =
        partition_brep_face_incidence(t, &faces, incidence(t, &faces), budget.max_source_elements)
            .map_err(|error| match error {
                rcmg_topo::BRepFaceComponentError::Budget => Error::Budget,
                _ => Error::RegionClassification("ownership.incidence: Face边邻接分量未获认证"),
            })?;
    let mut plan = assignment::assign(t, &old_shells, &members, groups, original_roots)?;
    // 原未变Solid/Loop/Point根仍保留；退役Shell/Face容器不能作为seed恢复。
    plan.seeds
        .extend(original_roots.iter().filter_map(|&root| match root {
            E::Solid(_) | E::Loop(_) | E::Vertex(_) => Some(root),
            _ => None,
        }));
    // 原边及真正新增覆盖保留；只排除本次谱系明确退役的临时pending重复child。
    plan.seeds.extend(
        (0..t.edges.len())
            .map(rcmg_topo::EdgeId)
            .filter(|edge| !aliases.contains_key(edge))
            .map(E::Edge),
    );
    Ok(plan)
}
fn incidence<'a>(
    t: &'a BRepTopology,
    faces: &'a [FaceId],
) -> impl Iterator<Item = (FaceId, OrientedEdge)> + 'a {
    faces.iter().flat_map(move |&face| {
        core::iter::once(t.faces[face.0].outer_loop)
            .chain(t.faces[face.0].inner_loops.iter().copied())
            .flat_map(move |ring| t.loops[ring.0].edges.iter().copied())
            .map(move |edge| (face, edge))
    })
}
