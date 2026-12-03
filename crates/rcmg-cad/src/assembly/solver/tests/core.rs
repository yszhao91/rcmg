//! core 装配求解契约测试。

use crate::assembly::document::{Assembly, PartId, PartReference};
use crate::assembly::solver::{AssemblySolver, DOFStatus, SolverParams, SolverStrategy};

#[test]
fn test_solver_creation() {
    let solver = AssemblySolver::new();
    assert!(matches!(&solver.strategy, SolverStrategy::Hierarchical));
}

#[test]
fn test_dof_analysis() {
    let mut assembly = Assembly::new("测试装配体");

    let part_id = PartId::new(100);
    assembly.add_part_to_library(part_id, PartReference::external("test.step"));

    let comp1 = assembly.add_component("零件-1", part_id).unwrap();
    let _comp2 = assembly.add_component("零件-2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    let solver = AssemblySolver::new();
    let dof_analysis = solver.analyze_dof(&assembly).unwrap();

    // 1个固定组件，1个可动组件 = 6个自由度
    assert_eq!(dof_analysis.total_dof, 6);
    assert_eq!(dof_analysis.constrained_dof, 0);
    assert_eq!(dof_analysis.remaining_dof, 6);
    assert_eq!(dof_analysis.status, DOFStatus::UnderConstrained(6));
}

#[test]
fn test_solver_params() {
    let params = SolverParams::default();
    assert_eq!(params.max_iterations, 100);
    assert_eq!(params.tolerance, 1e-6);
}

#[test]
fn test_solver_strategy() {
    let solver = AssemblySolver::new();
    assert!(matches!(&solver.strategy, SolverStrategy::Hierarchical));

    let solver2 = solver.with_strategy(SolverStrategy::Sequential);
    assert!(matches!(&solver2.strategy, SolverStrategy::Sequential));

    let solver3 = solver2.with_strategy(SolverStrategy::Simultaneous);
    assert!(matches!(&solver3.strategy, SolverStrategy::Simultaneous));
}
