//! 组件→原容器的确定性身份适配；连通算法唯一位于Topo。
use super::*;
use rcmg_topo::{BRepFaceComponent, BRepShell};
pub(super) fn assign(
    t: &mut BRepTopology,
    old_shells: &[BRepShell],
    members: &[BTreeSet<FaceId>],
    groups: Vec<BRepFaceComponent>,
    roots: &[E],
) -> Result<Ownership, Error> {
    let mut used = BTreeSet::new();
    let mut shell_results = vec![Vec::new(); old_shells.len()];
    let mut seeds = Vec::new();
    let mut owners_by_face = BTreeMap::<FaceId, Vec<usize>>::new();
    for (at, old) in members.iter().enumerate() {
        for &face in old {
            owners_by_face.entry(face).or_default().push(at);
        }
    }
    let old_sets = old_shells
        .iter()
        .map(|shell| shell.faces.iter().copied().collect::<BTreeSet<_>>())
        .collect::<Vec<_>>();
    let standalone = roots
        .iter()
        .filter_map(|r| match r {
            E::Face(f) => Some(*f),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    for group in groups {
        let set = group.faces.iter().copied().collect::<BTreeSet<_>>();
        let owners = group
            .faces
            .iter()
            .flat_map(|face| owners_by_face.get(face).into_iter().flatten().copied())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        // 闭实体/闭曲面声明不因画线自动降级、合并或升级；仍需原完整几何审计。
        if owners
            .iter()
            .any(|&at| old_shells[at].closed != group.closed)
        {
            return Err(Error::RegionClassification(
                "ownership.closed_sense: 新分量与原容器闭合声明不一致",
            ));
        }
        if owners.is_empty() && group.faces.len() == 1 && standalone.contains(&group.faces[0]) {
            seeds.push(E::Face(group.faces[0]));
            continue;
        }
        if owners.is_empty() && group.closed {
            return Err(Error::RegionClassification(
                "ownership.unowned_closed: 闭分量没有原容器归属",
            ));
        }
        // 单原壳扩展保槽/ID。多开放壳合并保最小原槽，split后其余组件申请真正新容器。
        let slot = owners.iter().copied().find(|at| !used.contains(at));
        let shell = match slot {
            Some(at) => {
                used.insert(at);
                ShellId(at)
            }
            None => t.add_shell(group.closed),
        };
        // 未变容器连Face行的原顺序也保留，不因全事件分组重排无关作者。
        let unchanged_order = slot.filter(|&at| old_sets[at] == set);
        t.shells[shell.0].faces = unchanged_order
            .map(|at| old_shells[at].faces.clone())
            .unwrap_or(group.faces);
        for &old in &owners {
            shell_results[old].push(shell);
        }
        seeds.push(E::Shell(shell));
    }
    let mut shell_changes = Vec::new();
    for (at, mut results) in shell_results.into_iter().enumerate() {
        results.sort_unstable();
        results.dedup();
        if results.is_empty() {
            return Err(Error::RegionClassification(
                "ownership.missing_result: 原Shell没有存续结果",
            ));
        }
        if old_shells[at].closed && results != [ShellId(at)] {
            return Err(Error::RegionClassification(
                "ownership.closed_identity: 闭Shell身份不能自动分裂或替换",
            ));
        }
        // 同槽壳的成员更新沿原Line合同；实际容器合并/分裂才新增Shell演化。
        if results != [ShellId(at)] {
            shell_changes.push((ShellId(at), results));
        }
    }
    Ok(Ownership {
        seeds,
        shell_changes,
    })
}
