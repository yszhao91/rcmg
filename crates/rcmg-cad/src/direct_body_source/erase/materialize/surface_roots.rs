//! 删除后非流形点接触面片集合：退役本笔不再成立的Shell组织，保原真实面根。
use super::*;
use crate::direct_body_source::DirectBodySourceError;
use rcmg_topo::{
    ExactBRepValidationIssueKind as Issue, ExactTopologyEntity as Entity,
    ExactValidationSeverity as Severity,
};

/// 只消费原完整候选准入的报告，不复制fan/连通/几何算法，不降低strict报告等级。
pub(super) fn retire_pinched_shells(
    previous: &DirectBodySource,
    plan: &Plan,
    trial: &mut Trial,
    error: &DirectBodySourceError,
) -> Result<bool, Error> {
    let DirectBodySourceError::TopologyValidation(report) = error else {
        return Ok(false);
    };
    let mut bad = BTreeSet::new();
    for issue in report
        .issues
        .iter()
        .filter(|q| q.severity == Severity::Error)
    {
        let (Entity::Shell(id), Issue::NonManifoldVertex { .. }) = (issue.entity, &issue.kind)
        else {
            return Ok(false);
        };
        bad.insert(id.0);
    }
    if bad.is_empty() {
        return Ok(false);
    }
    let invalid = plan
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
    let mut affected = BTreeSet::new();
    for original in &previous.shells {
        if !original.faces.iter().any(|f| invalid.contains(f.as_str())) {
            continue;
        }
        affected.insert(original.id.as_str());
        if let Some(targets) = trial.modified.get(&Ref {
            kind: Kind::Shell,
            id: original.id.clone(),
        }) {
            affected.extend(
                targets
                    .iter()
                    .filter(|r| r.kind == Kind::Shell)
                    .map(|r| r.id.as_str()),
            );
        }
    }
    let mut retiring = Vec::new();
    for &at in &bad {
        let Some(shell) = trial.source.shells.get(at) else {
            return Err(Error::Topology(
                rcmg_topo::BRepEdgeEraseError::InvalidTopology,
            ));
        };
        let summary = report.shells.iter().find(|s| s.shell_id.0 == at);
        if shell.closed
            || shell.faces.is_empty()
            || !affected.contains(shell.id.as_str())
            || trial
                .source
                .solids
                .iter()
                .any(|s| s.outer_shell == shell.id || s.inner_shells.contains(&shell.id))
            || summary.is_none_or(|s| {
                s.closed || s.manifold || !s.orientable || s.connected_components != 1
            })
        {
            return Ok(false);
        }
        let faces = shell
            .faces
            .iter()
            .map(|id| Ref {
                kind: Kind::Face,
                id: id.clone(),
            })
            .collect::<BTreeSet<_>>();
        // 只退役真实本笔Shell组织；每个Face仍必须在candidate中且属于这份原计划。
        if faces
            .iter()
            .any(|f| !trial.source.faces.iter().any(|q| q.id == f.id))
        {
            return Err(Error::Topology(
                rcmg_topo::BRepEdgeEraseError::InvalidTopology,
            ));
        }
        retiring.push((
            Ref {
                kind: Kind::Shell,
                id: shell.id.clone(),
            },
            faces,
        ));
    }
    drop(affected);
    // 至此所有结构准入通过才写临时候选，外部ID与历史完全未进入。
    for (shell, faces) in retiring {
        let mut replaced = false;
        for targets in trial.modified.values_mut() {
            if targets.remove(&shell) {
                targets.extend(faces.iter().cloned());
                replaced = true;
            }
        }
        if !replaced {
            if !previous.shells.iter().any(|s| s.id == shell.id) {
                return Err(Error::Topology(
                    rcmg_topo::BRepEdgeEraseError::InvalidTopology,
                ));
            }
            for face in faces {
                trial.relates(shell.clone(), face);
            }
        }
        trial.source.shells.retain(|s| s.id != shell.id);
    }
    Ok(true)
}
#[cfg(all(test, feature = "std", feature = "serde_json"))]
mod tests;
