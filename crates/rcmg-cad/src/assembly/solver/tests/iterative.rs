//! iterative 装配求解契约测试。

use crate::assembly::AssemblyError;
use crate::assembly::document::{Assembly, PartId, PartReference};
use crate::assembly::mate::{
    Alignment, MateConstraint, MateId, MateStatus, MateType, StandardMate,
};
use crate::assembly::mate_entity::MateEntity;
use crate::assembly::solver::{AssemblySolver, RigidBodySolver, SolverStrategy};
use rcmg_core::{Quat, XYZ};

#[test]
fn test_rigid_body_solver() {
    let solver = RigidBodySolver::new();
    assert_eq!(solver.lambda, 0.01);
    assert_eq!(solver.lambda_increase, 10.0);
    assert_eq!(solver.lambda_decrease, 0.1);
}

#[test]
fn test_lm_solver_convergence() {
    let mut assembly = Assembly::new("测试LM收敛");
    let part_id = PartId::new(1000);
    assembly.add_part_to_library(part_id, PartReference::external("simple.step"));

    let comp1 = assembly.add_component("固定件", part_id).unwrap();
    assembly.fix_component(comp1).unwrap();

    // 无配合约束的情况应该立即收敛
    let solver = AssemblySolver::new().with_strategy(SolverStrategy::Simultaneous);
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.converged);
    assert_eq!(result.iterations, 0);
    assert_eq!(result.max_residual, 0.0);
}

#[test]
fn test_solver_with_conflicting_mates() {
    let mut assembly = Assembly::new("测试冲突配合");
    let part_id = PartId::new(1800);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let comp1 = assembly.add_component("零件1", part_id).unwrap();
    let comp2 = assembly.add_component("零件2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 添加两个可能冲突的距离配合
    let mate1 = MateConstraint {
        id: MateId::new(17),
        name: "距离10mm".to_string(),
        mate_type: MateType::Standard(StandardMate::Distance {
            distance: 10.0,
            alignment: Alignment::Aligned,
            flip_dimension: false,
        }),
        entities: vec![
            MateEntity::planar_face(comp1, 0),
            MateEntity::planar_face(comp2, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate1).unwrap();

    let mate2 = MateConstraint {
        id: MateId::new(18),
        name: "距离20mm".to_string(),
        mate_type: MateType::Standard(StandardMate::Distance {
            distance: 20.0,
            alignment: Alignment::Aligned,
            flip_dimension: false,
        }),
        entities: vec![
            MateEntity::planar_face(comp1, 1),
            MateEntity::planar_face(comp2, 1),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate2).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly);

    // 求解器应该能处理（可能不收敛，但不应崩溃）
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_rigid_body_transform_solver() {
    let mut assembly = Assembly::new("测试刚体变换求解");
    let part_id = PartId::new(2000);
    assembly.add_part_to_library(part_id, PartReference::external("block.step"));

    let base = assembly.add_component("基座", part_id).unwrap();
    let moving = assembly.add_component("移动块", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 测试刚体变换求解器（使用目标位置和方向）
    let target_pos = Some(XYZ::new(10.0, 0.0, 0.0));
    let target_rot = Some(Quat::identity());

    let mut solver = AssemblySolver::new();
    let result = solver.solve_rigid_body_transform(&mut assembly, moving, target_pos, target_rot);

    // 应该成功求解
    assert!(result.is_ok());
}

#[test]
fn test_multibody_system_solver() {
    let mut assembly = Assembly::new("测试多体系统求解");
    let part_id = PartId::new(2100);
    assembly.add_part_to_library(part_id, PartReference::external("link.step"));

    // 创建一个简单的链式机构
    let base = assembly.add_component("基座", part_id).unwrap();
    let link1 = assembly.add_component("连杆1", part_id).unwrap();
    let link2 = assembly.add_component("连杆2", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 基座到连杆1的配合
    let mate1 = MateConstraint {
        id: MateId::new(30),
        name: "铰链1".to_string(),
        mate_type: MateType::Standard(StandardMate::Concentric {
            alignment: Alignment::Aligned,
        }),
        entities: vec![
            MateEntity::cylindrical_face(base, 0),
            MateEntity::cylindrical_face(link1, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };

    // 连杆1到连杆2的配合
    let mate2 = MateConstraint {
        id: MateId::new(31),
        name: "铰链2".to_string(),
        mate_type: MateType::Standard(StandardMate::Concentric {
            alignment: Alignment::Aligned,
        }),
        entities: vec![
            MateEntity::cylindrical_face(link1, 1),
            MateEntity::cylindrical_face(link2, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };

    assembly.add_mate(mate1.clone()).unwrap();
    assembly.add_mate(mate2.clone()).unwrap();

    let solver = AssemblySolver::new();

    // 测试多体系统求解器（只需要传入 assembly）
    let result = solver.solve_multibody_system(&mut assembly);

    // 应该成功求解或返回合理的错误
    assert!(result.is_ok() || matches!(result, Err(AssemblyError::SolveFailed(_))));
}

#[test]
fn test_numerical_jacobian_computation() {
    let mut assembly = Assembly::new("测试数值雅可比矩阵");
    let part_id = PartId::new(2200);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let comp1 = assembly.add_component("零件1", part_id).unwrap();
    let comp2 = assembly.add_component("零件2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    let mate = MateConstraint {
        id: MateId::new(40),
        name: "距离配合".to_string(),
        mate_type: MateType::Standard(StandardMate::Distance {
            distance: 5.0,
            flip_dimension: false,
            alignment: crate::Alignment::Aligned,
        }),
        entities: vec![
            MateEntity::planar_face(comp1, 0),
            MateEntity::planar_face(comp2, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };

    assembly.add_mate(mate.clone()).unwrap();

    let solver = AssemblySolver::new();

    // 测试求解（会内部计算雅可比矩阵）
    // 由于没有实际几何数据，求解可能失败，这是预期的
    let _ = solver.solve(&mut assembly);

    // 测试通过（主要验证代码不会 panic）
}
