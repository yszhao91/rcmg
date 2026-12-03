//! 保持三个CAD图消费者各自的选集、前缀、FIFO与原作者合同。

use rcmg_cad::{
    assembly::{
        AssemblyId, ComponentId,
        occurrence::{AssemblyOccurrence, AssemblyOccurrenceDag, OccurrenceTarget},
        sequence::*,
    },
    parametric::{DependencyGraph, FeatureError, FeatureId},
};
use std::collections::BTreeSet;

#[test]
fn selected_feature_subgraph_keeps_external_edges_and_lifo_order() {
    let mut graph = DependencyGraph::new();
    let ids = [0, 1, 2, 3, 4, 99].map(FeatureId::new);
    graph.add_dependency(ids[2], ids[0]);
    graph.add_dependency(ids[1], ids[0]);
    graph.add_dependency(ids[0], ids[5]);
    assert_eq!(
        graph.topological_sort(&ids[..5]).unwrap(),
        [ids[4], ids[3], ids[0], ids[1], ids[2]]
    );
    assert!(matches!(
        graph.topological_sort(&[ids[0], ids[0]]),
        Err(FeatureError::CircularDependency)
    ));
    graph.add_dependency(ids[5], ids[5]);
    assert_eq!(graph.topological_sort(&[ids[1]]).unwrap(), [ids[1]]);
    assert_eq!(graph.get_dependents(ids[0]), [ids[2], ids[1]]);
}

#[test]
fn sequence_keeps_executable_prefix_and_independent_diagnostics() {
    let mut sequence = AssemblySequence::new(
        AssemblySequenceId::new(1),
        "校验",
        AssemblySequenceDirection::Assembly,
    );
    for id in 1..=4 {
        let mut step =
            AssemblyStep::new(AssemblyStepId::new(id), "检查", AssemblyStepKind::Inspect);
        step.predecessors = match id {
            1 => vec![AssemblyStepId::new(2)],
            2 => vec![AssemblyStepId::new(1)],
            4 => vec![
                AssemblyStepId::new(3),
                AssemblyStepId::new(3),
                AssemblyStepId::new(99),
            ],
            _ => vec![],
        };
        sequence.steps.push(step);
    }
    let before = sequence.clone();
    let report = sequence.validate(&BTreeSet::new(), &BTreeSet::new());
    assert!(!report.valid);
    assert_eq!(
        report.topological_order,
        [AssemblyStepId::new(3), AssemblyStepId::new(4)]
    );
    for code in [
        AssemblySequenceDiagnosticCode::DependencyCycle,
        AssemblySequenceDiagnosticCode::MissingPredecessor,
        AssemblySequenceDiagnosticCode::DuplicatePredecessor,
    ] {
        assert!(report.diagnostics.iter().any(|issue| issue.code == code));
    }
    assert_eq!(sequence, before);
}

#[test]
fn assembly_definitions_keep_fifo_and_occurrence_insertion_order() {
    let mut graph = AssemblyOccurrenceDag::new(AssemblyId::new(1));
    for id in 2..=4 {
        graph.add_assembly_definition(AssemblyId::new(id)).unwrap();
    }
    for (id, owner, target) in [(10, 1, 4), (11, 1, 2), (12, 2, 3), (13, 1, 2)] {
        graph
            .add_occurrence(AssemblyOccurrence {
                id: ComponentId::new(id),
                owner: AssemblyId::new(owner),
                target: OccurrenceTarget::Assembly(AssemblyId::new(target)),
            })
            .unwrap();
    }
    assert_eq!(
        graph.topological_definitions().unwrap(),
        [1, 4, 2, 3].map(AssemblyId::new)
    );
    assert_eq!(
        graph.children(AssemblyId::new(1)).unwrap(),
        [10, 11, 13].map(ComponentId::new)
    );
    assert!(graph.validate().is_valid());
}

#[test]
#[ignore = "显式冻结旧/新公开消费者的960组实际输出，不复制排序实现"]
fn capture_selected_feature_orders() {
    for mask in 0..64 {
        let mut graph = DependencyGraph::new();
        let mut bit = 0;
        for dependency in 0..4 {
            for dependent in dependency + 1..4 {
                if mask & (1 << bit) != 0 {
                    graph.add_dependency(FeatureId::new(dependent), FeatureId::new(dependency));
                }
                bit += 1;
            }
        }
        for selected in 1..16 {
            let nodes: Vec<_> = (0..4)
                .filter(|node| selected & (1 << node) != 0)
                .map(FeatureId::new)
                .collect();
            let order: Vec<_> = graph
                .topological_sort(&nodes)
                .unwrap()
                .into_iter()
                .map(|node| node.0)
                .collect();
            println!("CAD_ORDER mask={mask} selected={selected} ids={order:?}");
        }
    }
}

#[test]
#[ignore = "显式运行同配置排序计时，不作为CAD视口帧率验收"]
fn profile_selected_feature_sorting() {
    use std::{hint::black_box, time::Instant};
    for count in [1024, 4096] {
        let mut graph = DependencyGraph::new();
        let nodes: Vec<_> = (0..count).map(FeatureId::new).collect();
        for pair in nodes.windows(2) {
            graph.add_dependency(pair[1], pair[0]);
        }
        for round in 0..7 {
            let start = Instant::now();
            let order = black_box(&graph)
                .topological_sort(black_box(&nodes))
                .unwrap();
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(order, nodes);
            println!("CAD_SORT nodes={count} round={round} ms={ms:.6}");
        }
    }
}
