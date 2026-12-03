use rcmg_cad::assembly::*;
use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

#[test]
fn test_numerical_instability() {
    let mut assembly = Assembly::new("数值不稳定");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let base = assembly.add_component("底座", part_id).unwrap();
    let part = assembly.add_component("零件", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 设置极端初始位姿
    assembly
        .set_component_transform(
            part,
            CoordinateSystem::identity().translated(XYZ::new(1e6, 1e6, 1e6)),
        )
        .unwrap();

    // 添加约束
    let mate = MateConstraint::new_distance(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part, 1),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate).unwrap();

    let result = assembly.solve();
    // 求解器应该能处理或报告数值问题
    if let Ok(res) = result {
        println!(
            "数值不稳定测试: 收敛={}, 迭代={}",
            res.converged, res.iterations
        );
    }
}

#[test]
fn test_degenerate_geometry() {
    let mut assembly = Assembly::new("退化几何");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let base = assembly.add_component("底座", part_id).unwrap();
    let part = assembly.add_component("零件", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 零距离配合（退化情况）
    let mate = MateConstraint::new_distance(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part, 1),
        0.0, // 零距离
        Alignment::Aligned,
    );
    assembly.add_mate(mate).unwrap();

    let result = assembly.solve().unwrap();
    assert!(result.converged);
}

#[test]
fn test_extreme_distances() {
    let mut assembly = Assembly::new("极端距离");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let base = assembly.add_component("底座", part_id).unwrap();
    let part = assembly.add_component("零件", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 极大距离
    let mate = MateConstraint::new_distance(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part, 1),
        1e6, // 1000km
        Alignment::Aligned,
    );
    assembly.add_mate(mate).unwrap();

    let result = assembly.solve().unwrap();
    assert!(result.converged);
}

#[test]
fn test_extreme_angles() {
    let mut assembly = Assembly::new("极端角度");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let base = assembly.add_component("底座", part_id).unwrap();
    let part = assembly.add_component("零件", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 极小角度（接近0度）
    let mate = MateConstraint::new_angle(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part, 1),
        0.001, // 0.001弧度 ≈ 0.057度
        Alignment::Aligned,
    );
    assembly.add_mate(mate).unwrap();

    let result = assembly.solve().unwrap();
    assert!(result.converged);
}
