use super::*;
use crate::assembly::{ComponentId, ConfigurationId};
use alloc::{collections::BTreeSet, vec};

fn known_components() -> BTreeSet<ComponentId> {
    [ComponentId::new(1), ComponentId::new(2)].into_iter().collect()
}

#[test]
fn validation_detects_cycles_and_missing_targets() {
    let mut sequence = AssemblySequence::new(
        AssemblySequenceId::new(1), "装配", AssemblySequenceDirection::Assembly,
    );
    let mut first = AssemblyStep::new(AssemblyStepId::new(1), "插入", AssemblyStepKind::Insert);
    first.predecessors.push(AssemblyStepId::new(2));
    let mut second = AssemblyStep::new(AssemblyStepId::new(2), "紧固", AssemblyStepKind::Fasten);
    second.component_ids.push(ComponentId::new(9));
    second.predecessors.push(AssemblyStepId::new(1));
    sequence.steps = vec![first, second];
    let report = sequence.validate(&known_components(), &BTreeSet::<ConfigurationId>::new());
    assert!(!report.valid);
    assert!(report.diagnostics.iter().any(|item| item.code == AssemblySequenceDiagnosticCode::DependencyCycle));
    assert!(report.diagnostics.iter().any(|item| item.code == AssemblySequenceDiagnosticCode::MissingComponent));
}

#[test]
fn schedule_respects_dependencies_and_station_exclusion() {
    let mut sequence = AssemblySequence::new(
        AssemblySequenceId::new(1), "装配", AssemblySequenceDirection::Assembly,
    );
    let mut first = AssemblyStep::new(AssemblyStepId::new(1), "定位", AssemblyStepKind::Insert);
    first.component_ids.push(ComponentId::new(1)); first.estimated_duration_seconds = 5.0;
    first.station = Some("A".into());
    let mut second = AssemblyStep::new(AssemblyStepId::new(2), "检查", AssemblyStepKind::Inspect);
    second.estimated_duration_seconds = 2.0; second.station = Some("A".into());
    let mut third = AssemblyStep::new(AssemblyStepId::new(3), "紧固", AssemblyStepKind::Fasten);
    third.component_ids.push(ComponentId::new(2)); third.predecessors.push(first.id);
    third.estimated_duration_seconds = 4.0; third.station = Some("B".into());
    sequence.steps = vec![first, second, third];
    let validation = sequence.validate(&known_components(), &BTreeSet::new());
    let schedule = sequence.schedule(&validation).expect("有效工序应可调度");
    assert_eq!(schedule.makespan_seconds, 9.0);
    assert_eq!(schedule.entries[1].earliest_start_seconds, 5.0);
    assert_eq!(schedule.critical_path, vec![AssemblyStepId::new(1), AssemblyStepId::new(3)]);
}
