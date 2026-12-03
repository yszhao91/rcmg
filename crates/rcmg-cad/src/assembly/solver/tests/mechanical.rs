//! mechanical 装配求解契约测试。

use super::super::AssemblySolver;
use crate::assembly::document::{Assembly, PartId, PartReference};
use crate::assembly::mate::{
    CamType, MateConstraint, MateId, MateStatus, MateType, MechanicalMate,
};
use crate::assembly::mate_entity::MateEntity;

#[test]
fn test_gear_mate_solving() {
    let mut assembly = Assembly::new("测试齿轮配合");
    let part_id = PartId::new(800);
    assembly.add_part_to_library(part_id, PartReference::external("gear.step"));

    let comp1 = assembly.add_component("齿轮1", part_id).unwrap();
    let comp2 = assembly.add_component("齿轮2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 添加齿轮配合（传动比2:1）
    let mate = MateConstraint {
        id: MateId::new(7),
        name: "齿轮传动".to_string(),
        mate_type: MateType::Mechanical(MechanicalMate::Gear {
            ratio: 2.0,
            reverse: false,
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
fn test_gear_mate() {
    let mut assembly = Assembly::new("测试齿轮配合");
    let part_id = PartId::new(1100);
    assembly.add_part_to_library(part_id, PartReference::external("gear.step"));

    let gear1 = assembly.add_component("齿轮1", part_id).unwrap();
    let gear2 = assembly.add_component("齿轮2", part_id).unwrap();

    assembly.fix_component(gear1).unwrap();

    let mate = MateConstraint {
        id: MateId::new(10),
        name: "齿轮配合".to_string(),
        mate_type: MateType::Mechanical(MechanicalMate::Gear {
            ratio: 2.0,
            reverse: false,
        }),
        entities: vec![
            MateEntity::cylindrical_face(gear1, 0),
            MateEntity::cylindrical_face(gear2, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.max_residual.is_finite());
}

#[test]
fn test_cam_mate() {
    let mut assembly = Assembly::new("测试凸轮配合");
    let part_id = PartId::new(1200);
    assembly.add_part_to_library(part_id, PartReference::external("cam.step"));

    let cam = assembly.add_component("凸轮", part_id).unwrap();
    let follower = assembly.add_component("从动件", part_id).unwrap();

    assembly.fix_component(cam).unwrap();

    let mate = MateConstraint {
        id: MateId::new(11),
        name: "凸轮配合".to_string(),
        mate_type: MateType::Mechanical(MechanicalMate::Cam {
            cam_type: CamType::Disk,
        }),
        entities: vec![
            MateEntity::cylindrical_face(cam, 0),
            MateEntity::vertex(follower, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.max_residual.is_finite());
}

#[test]
fn test_rack_pinion_mate() {
    let mut assembly = Assembly::new("测试齿轮齿条配合");
    let part_id = PartId::new(1300);
    assembly.add_part_to_library(part_id, PartReference::external("rack.step"));

    let pinion = assembly.add_component("齿轮", part_id).unwrap();
    let rack = assembly.add_component("齿条", part_id).unwrap();

    assembly.fix_component(rack).unwrap();

    let mate = MateConstraint {
        id: MateId::new(12),
        name: "齿轮齿条配合".to_string(),
        mate_type: MateType::Mechanical(MechanicalMate::RackPinion {
            pitch_diameter: 20.0,
            reverse: false,
        }),
        entities: vec![
            MateEntity::axis(pinion, 0),
            MateEntity::linear_edge(rack, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.max_residual.is_finite());
}

#[test]
fn test_hinge_mate() {
    let mut assembly = Assembly::new("测试铰链配合");
    let part_id = PartId::new(1400);
    assembly.add_part_to_library(part_id, PartReference::external("hinge.step"));

    let base = assembly.add_component("基座", part_id).unwrap();
    let door = assembly.add_component("门", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    let mate = MateConstraint {
        id: MateId::new(13),
        name: "铰链配合".to_string(),
        mate_type: MateType::Mechanical(MechanicalMate::Hinge {
            angle_limits: Some((-90.0, 90.0)),
        }),
        entities: vec![
            MateEntity::planar_face(base, 0),
            MateEntity::planar_face(door, 0),
            MateEntity::axis(base, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.max_residual.is_finite());
}

#[test]
fn test_slider_mate() {
    let mut assembly = Assembly::new("测试滑块配合");
    let part_id = PartId::new(1500);
    assembly.add_part_to_library(part_id, PartReference::external("slider.step"));

    let rail = assembly.add_component("导轨", part_id).unwrap();
    let slider = assembly.add_component("滑块", part_id).unwrap();

    assembly.fix_component(rail).unwrap();

    let mate = MateConstraint {
        id: MateId::new(14),
        name: "滑块配合".to_string(),
        mate_type: MateType::Mechanical(MechanicalMate::Slider {
            distance_limits: Some((0.0, 100.0)),
        }),
        entities: vec![
            MateEntity::planar_face(rail, 0),
            MateEntity::planar_face(slider, 0),
            MateEntity::linear_edge(rail, 0),
        ],
        status: MateStatus::Unresolved,
        enabled: true,
        is_reference: false,
        priority: 0,
    };
    assembly.add_mate(mate).unwrap();

    let solver = AssemblySolver::new();
    let result = solver.solve(&mut assembly).unwrap();

    assert!(result.max_residual.is_finite());
}
