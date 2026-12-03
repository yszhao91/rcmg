//! 原生直接作者的顶层开放壳策略；其余拓扑准入全部保留原公共验证器诊断。
use rcmg_topo::{
    BRepTopology, ExactBRepValidationIssue as Issue, ExactBRepValidationIssueKind as Kind,
    ExactBRepValidationReport as Report, ExactTopologyEntity as Entity,
    ExactValidationSeverity as Severity, SurfaceGeometry,
};

pub(super) fn top_level_open_shells(topology: &BRepTopology, report: &mut Report) {
    // 原验证器将任何无solid owner的shell标为Orphan。直接作者允许顶层开放壳，
    // 但不能把它绑到假solid，也不能因此吞掉低维孤立元素或错误的壳/面归属。
    if !topology.solids.is_empty()
        || topology.shells.is_empty()
        || topology
            .shells
            .iter()
            .any(|shell| shell.closed || shell.faces.is_empty())
        || topology
            .faces
            .iter()
            .any(|face| !matches!(face.surface, SurfaceGeometry::Plane(_)))
        || report.shells.len() != topology.shells.len()
        || report.shells.iter().any(|shell| {
            shell.closed || !shell.manifold || !shell.orientable || shell.connected_components != 1
        })
        || report.issues.iter().any(|issue| {
            issue.severity == Severity::Error && !is_top_level_shell_owner_issue(topology, issue)
        })
    {
        return;
    }
    // 上述完整报告已经证明所有面唯一属于合法壳，且不存在其它Error。
    // 仅对这个source所有者特有的‘顶层shell没有solid owner’逐项降级。
    for issue in &mut report.issues {
        if is_top_level_shell_owner_issue(topology, issue) {
            issue.severity = Severity::Warning;
        }
    }
}

fn is_top_level_shell_owner_issue(topology: &BRepTopology, issue: &Issue) -> bool {
    let (Entity::Shell(id), Kind::Orphan) = (issue.entity, &issue.kind) else {
        return false;
    };
    topology
        .shells
        .get(id.0)
        .is_some_and(|shell| shell.id == id && !shell.closed && !shell.faces.is_empty())
}
