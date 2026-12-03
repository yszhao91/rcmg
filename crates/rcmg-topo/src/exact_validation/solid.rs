use alloc::collections::{BTreeMap, BTreeSet};

use super::types::push;
use super::{
    ExactBRepValidationIssueKind as Kind, ExactBRepValidationOptions as Options,
    ExactBRepValidationReport as Report, ExactTopologyEntity as Entity,
    ExactValidationSeverity as Severity,
};
use crate::{BRepTopology, ShellId};

pub(super) fn validate_solids(topology: &BRepTopology, options: Options, report: &mut Report) {
    let analyses: BTreeMap<usize, bool> = report
        .shells
        .iter()
        .map(|analysis| (analysis.shell_id.0, analysis.closed))
        .collect();
    let mut owners = BTreeMap::new();
    for (solid_index, solid) in topology.solids.iter().enumerate() {
        validate_shell_ref(
            topology,
            &analyses,
            solid_index,
            solid.outer_shell,
            &mut owners,
            report,
        );
        let mut inner = BTreeSet::new();
        for shell_id in &solid.inner_shells {
            if *shell_id == solid.outer_shell {
                push(
                    report,
                    Severity::Error,
                    Entity::Solid(solid_index),
                    Kind::OuterShellRepeatedAsInner(*shell_id),
                );
            }
            if !inner.insert(shell_id.0) {
                push(
                    report,
                    Severity::Error,
                    Entity::Solid(solid_index),
                    Kind::DuplicateInnerShell(*shell_id),
                );
            }
            validate_shell_ref(
                topology,
                &analyses,
                solid_index,
                *shell_id,
                &mut owners,
                report,
            );
        }
    }
    let severity = if options.reject_orphans {
        Severity::Error
    } else {
        Severity::Warning
    };
    for shell in &topology.shells {
        if !owners.contains_key(&shell.id.0) {
            push(report, severity, Entity::Shell(shell.id), Kind::Orphan);
        }
    }
}

fn validate_shell_ref(
    topology: &BRepTopology,
    analyses: &BTreeMap<usize, bool>,
    solid_index: usize,
    shell_id: ShellId,
    owners: &mut BTreeMap<usize, usize>,
    report: &mut Report,
) {
    if topology.get_shell(shell_id).is_none() {
        push(
            report,
            Severity::Error,
            Entity::Solid(solid_index),
            Kind::MissingSolidShell(shell_id),
        );
        return;
    }
    if !analyses.get(&shell_id.0).copied().unwrap_or(false) {
        push(
            report,
            Severity::Error,
            Entity::Solid(solid_index),
            Kind::SolidUsesOpenShell(shell_id),
        );
    }
    if let Some(first) = owners.insert(shell_id.0, solid_index)
        && first != solid_index
    {
        push(
            report,
            Severity::Error,
            Entity::Shell(shell_id),
            Kind::ShellOwnedByMultipleSolids {
                first,
                second: solid_index,
            },
        );
    }
}
