use super::*;
use crate::assembly::{AssemblyId, ComponentId, PartId, tree::NodeId};
use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

fn occurrence(
    id: u64,
    owner: u64,
    target: OccurrenceTarget,
) -> AssemblyOccurrence {
    AssemblyOccurrence {
        id: ComponentId::new(id),
        owner: AssemblyId::new(owner),
        target,
    }
}

#[test]
fn shared_definition_expands_to_distinct_paths() {
    let mut dag = AssemblyOccurrenceDag::new(AssemblyId::new(1));
    dag.add_assembly_definition(AssemblyId::new(2))
        .expect("子装配定义应可登记");
    dag.add_occurrence(occurrence(
        10, 1, OccurrenceTarget::Assembly(AssemblyId::new(2)),
    )).expect("第一个子装配 occurrence 应可添加");
    dag.add_occurrence(occurrence(
        11, 1, OccurrenceTarget::Assembly(AssemblyId::new(2)),
    )).expect("第二个子装配 occurrence 应可添加");
    dag.add_occurrence(occurrence(
        20, 2, OccurrenceTarget::Part(PartId::new(100)),
    )).expect("共享定义中的零件 occurrence 应可添加");

    assert!(dag.validate().is_valid());
    let mut paths = alloc::vec::Vec::new();
    dag.depth_first_expand(|_, path| paths.push(path.instances.clone()));
    assert_eq!(paths, alloc::vec![
        alloc::vec![ComponentId::new(10)],
        alloc::vec![ComponentId::new(10), ComponentId::new(20)],
        alloc::vec![ComponentId::new(11)],
        alloc::vec![ComponentId::new(11), ComponentId::new(20)],
    ]);
}

#[test]
fn materialized_tree_preserves_repeated_component_paths() {
    let mut dag = AssemblyOccurrenceDag::new(AssemblyId::new(1));
    dag.add_assembly_definition(AssemblyId::new(2)).expect("定义应可登记");
    for id in [10, 11] {
        dag.add_occurrence(occurrence(
            id, 1, OccurrenceTarget::Assembly(AssemblyId::new(2)),
        )).expect("子装配 occurrence 应可添加");
    }
    dag.add_occurrence(occurrence(
        20, 2, OccurrenceTarget::Part(PartId::new(100)),
    )).expect("零件 occurrence 应可添加");
    let tree = dag.materialize_tree(
        |id| alloc::format!("assembly-{id:?}"),
        |id, _| alloc::format!("occurrence-{id:?}"),
    ).expect("DAG 应可投影");
    assert_eq!(tree.find_nodes(NodeId::Component(ComponentId::new(20))).len(), 2);
    assert_eq!(tree.find_nodes(NodeId::AssemblyOccurrence(ComponentId::new(10))).len(), 1);
    assert_eq!(tree.find_nodes(NodeId::AssemblyOccurrence(ComponentId::new(11))).len(), 1);
}

#[test]
fn assembly_definition_cycle_is_rejected() {
    let mut dag = AssemblyOccurrenceDag::new(AssemblyId::new(1));
    dag.add_assembly_definition(AssemblyId::new(2)).expect("定义 2 应可登记");
    dag.add_assembly_definition(AssemblyId::new(3)).expect("定义 3 应可登记");
    dag.add_occurrence(occurrence(
        10, 1, OccurrenceTarget::Assembly(AssemblyId::new(2)),
    )).expect("1 到 2 应可添加");
    dag.add_occurrence(occurrence(
        11, 2, OccurrenceTarget::Assembly(AssemblyId::new(3)),
    )).expect("2 到 3 应可添加");
    let result = dag.add_occurrence(occurrence(
        12, 3, OccurrenceTarget::Assembly(AssemblyId::new(1)),
    ));
    assert!(matches!(result, Err(OccurrenceDagError::AssemblyCycle { .. })));
}

#[test]
fn transaction_commits_valid_batch() {
    let mut dag = AssemblyOccurrenceDag::new(AssemblyId::new(1));
    let mut transaction = dag.transaction();
    transaction.staged_mut().add_assembly_definition(AssemblyId::new(2))
        .expect("定义应可登记");
    transaction.staged_mut().add_occurrence(occurrence(
        10, 1, OccurrenceTarget::Assembly(AssemblyId::new(2)),
    )).expect("occurrence 应可添加");
    let report = transaction.commit().expect("有效事务应提交");
    assert_eq!(report.before.assembly_definitions, 1);
    assert_eq!(report.after.assembly_definitions, 2);
    assert_eq!(dag.statistics().occurrences, 1);
}

#[test]
fn subassembly_target_transform_is_accumulated() {
    let mut dag = AssemblyOccurrenceDag::new(AssemblyId::new(1));
    dag.add_assembly_definition(AssemblyId::new(2)).expect("定义应可登记");
    dag.add_occurrence(occurrence(
        10, 1, OccurrenceTarget::Assembly(AssemblyId::new(2)),
    )).expect("子装配 occurrence 应可添加");
    let tree = dag.materialize_tree(
        |_| "assembly".into(),
        |_, _| "occurrence".into(),
    ).expect("DAG 应可投影");
    let path = tree.find_node(NodeId::AssemblyOccurrence(ComponentId::new(10)))
        .expect("子装配路径存在");
    let transform = tree.compute_world_transform(path, |node| match node {
        NodeId::Assembly(_) => Some(
            CoordinateSystem::identity().translated(XYZ::new(1.0, 0.0, 0.0)),
        ),
        NodeId::AssemblyOccurrence(_) => Some(
            CoordinateSystem::identity().translated(XYZ::new(0.0, 2.0, 0.0)),
        ),
        NodeId::Component(_) => None,
    }).expect("世界变换应可计算");
    assert!((transform.origin.x - 1.0).abs() < 1.0e-9);
    assert!((transform.origin.y - 2.0).abs() < 1.0e-9);
}
