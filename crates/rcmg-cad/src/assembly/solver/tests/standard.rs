//! standard 装配求解契约测试。

use super::super::AssemblySolver;
use crate::assembly::document::{Assembly, PartId, PartReference};
use crate::assembly::mate::{
    Alignment, MateConstraint, MateId, MateStatus, MateType, StandardMate,
};
use crate::assembly::mate_entity::MateEntity;

#[test]
fn test_coincident_mate_solving() {
    let mut assembly = Assembly::new("测试重合配合");
    let part_id = PartId::new(200);
    assembly.add_part_to_library(part_id, PartReference::external("box.step"));

    let comp1 = assembly.add_component("底座", part_id).unwrap();
    let comp2 = assembly.add_component("盖板", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 添加重合配合
    let mate = MateConstraint {
        id: MateId::new(1),
        name: "重合".to_string(),
        mate_type: MateType::Standard(StandardMate::Coincident {
            alignment: Alignment::Aligned,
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
    assembly.add_mate(mate).unwrap();

    // 求解
    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.iterations <= 100, "迭代次数应该合理");
}

#[test]
fn test_concentric_mate_solving() {
    let mut assembly = Assembly::new("测试同轴配合");
    let part_id = PartId::new(300);
    assembly.add_part_to_library(part_id, PartReference::external("shaft.step"));

    let comp1 = assembly.add_component("轴承座", part_id).unwrap();
    let comp2 = assembly.add_component("轴", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 添加同轴配合
    let mate = MateConstraint {
        id: MateId::new(2),
        name: "同轴".to_string(),
        mate_type: MateType::Standard(StandardMate::Concentric {
            alignment: Alignment::Aligned,
        }),
        entities: vec![
            MateEntity::cylindrical_face(comp1, 0),
            MateEntity::cylindrical_face(comp2, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.iterations <= 100);
}

#[test]
fn test_distance_mate_solving() {
    let mut assembly = Assembly::new("测试距离配合");
    let part_id = PartId::new(400);
    assembly.add_part_to_library(part_id, PartReference::external("plate.step"));

    let comp1 = assembly.add_component("板1", part_id).unwrap();
    let comp2 = assembly.add_component("板2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 添加距离配合（间隙5mm）
    let mate = MateConstraint {
        id: MateId::new(3),
        name: "距离5mm".to_string(),
        mate_type: MateType::Standard(StandardMate::Distance {
            distance: 5.0,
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
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.iterations <= 100);
}

#[test]
fn test_parallel_mate_solving() {
    let mut assembly = Assembly::new("测试平行配合");
    let part_id = PartId::new(500);
    assembly.add_part_to_library(part_id, PartReference::external("beam.step"));

    let comp1 = assembly.add_component("梁1", part_id).unwrap();
    let comp2 = assembly.add_component("梁2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 添加平行配合
    let mate = MateConstraint {
        id: MateId::new(4),
        name: "平行".to_string(),
        mate_type: MateType::Standard(StandardMate::Parallel {
            alignment: Alignment::Aligned,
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
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.iterations <= 100);
}

#[test]
fn test_perpendicular_mate_solving() {
    let mut assembly = Assembly::new("测试垂直配合");
    let part_id = PartId::new(600);
    assembly.add_part_to_library(part_id, PartReference::external("bracket.step"));

    let comp1 = assembly.add_component("支架1", part_id).unwrap();
    let comp2 = assembly.add_component("支架2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 添加垂直配合
    let mate = MateConstraint {
        id: MateId::new(5),
        name: "垂直".to_string(),
        mate_type: MateType::Standard(StandardMate::Perpendicular),
        entities: vec![
            MateEntity::planar_face(comp1, 0),
            MateEntity::planar_face(comp2, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.iterations <= 100);
}

#[test]
fn test_angle_mate_solving() {
    let mut assembly = Assembly::new("测试角度配合");
    let part_id = PartId::new(700);
    assembly.add_part_to_library(part_id, PartReference::external("arm.step"));

    let comp1 = assembly.add_component("臂1", part_id).unwrap();
    let comp2 = assembly.add_component("臂2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 添加角度配合（45度）
    let mate = MateConstraint {
        id: MateId::new(6),
        name: "角度45度".to_string(),
        mate_type: MateType::Standard(StandardMate::Angle {
            angle: std::f32::consts::PI / 4.0,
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
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.iterations <= 100);
}

#[test]
fn test_multiple_mates_solving() {
    let mut assembly = Assembly::new("测试多配合求解");
    let part_id = PartId::new(900);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let comp1 = assembly.add_component("基座", part_id).unwrap();
    let comp2 = assembly.add_component("零件", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 添加同轴配合
    let mate1 = MateConstraint {
        id: MateId::new(8),
        name: "同轴".to_string(),
        mate_type: MateType::Standard(StandardMate::Concentric {
            alignment: Alignment::Aligned,
        }),
        entities: vec![
            MateEntity::cylindrical_face(comp1, 0),
            MateEntity::cylindrical_face(comp2, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate1).unwrap();

    // 添加距离配合
    let mate2 = MateConstraint {
        id: MateId::new(9),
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
    assembly.add_mate(mate2).unwrap();

    // 求解多个配合
    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.iterations > 0, "应该进行了迭代");
    assert!(result.iterations <= 100, "迭代次数应该合理");
}
