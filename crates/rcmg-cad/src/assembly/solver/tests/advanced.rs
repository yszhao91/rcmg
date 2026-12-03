//! advanced 装配求解契约测试。

use crate::assembly::document::{Assembly, PartId, PartReference};
use crate::assembly::mate::{
    AdvancedMate, LimitType, MateConstraint, MateId, MateStatus, MateType,
};
use crate::assembly::mate_entity::MateEntity;
use crate::assembly::solver::AssemblySolver;

#[test]
fn test_advanced_path_mate() {
    let mut assembly = Assembly::new("测试路径配合");
    let part_id = PartId::new(1600);
    assembly.add_part_to_library(part_id, PartReference::external("path.step"));

    let path = assembly.add_component("路径", part_id).unwrap();
    let follower = assembly.add_component("跟随件", part_id).unwrap();

    assembly.fix_component(path).unwrap();

    let mate = MateConstraint {
        id: MateId::new(15),
        name: "路径配合".to_string(),
        mate_type: MateType::Advanced(AdvancedMate::Path {
            distance: 0.0,
            pitch: 0.0,
        }),
        entities: vec![
            MateEntity::vertex(follower, 0),
            MateEntity::linear_edge(path, 0),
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
fn test_advanced_limit_mate() {
    let mut assembly = Assembly::new("测试限制配合");
    let part_id = PartId::new(1700);
    assembly.add_part_to_library(part_id, PartReference::external("limit.step"));

    let base = assembly.add_component("基座", part_id).unwrap();
    let moving = assembly.add_component("移动件", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    let mate = MateConstraint {
        id: MateId::new(16),
        name: "限制配合".to_string(),
        mate_type: MateType::Advanced(AdvancedMate::Limit {
            limit_type: LimitType::Distance,
            minimum: 0.0,
            maximum: 50.0,
        }),
        entities: vec![MateEntity::axis(base, 0), MateEntity::axis(moving, 0)],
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
