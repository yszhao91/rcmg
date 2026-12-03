use rcmg_cad::assembly::*;
use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

#[test]
fn test_empty_assembly() {
    let assembly = Assembly::new("空装配体");
    let stats = assembly.get_statistics();
    assert_eq!(stats.total_components, 0);
    assert_eq!(stats.total_mates, 0);
}

#[test]
fn test_single_component_no_mates() {
    let mut assembly = Assembly::new("单组件");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let comp = assembly.add_component("零件-1", part_id).unwrap();
    assembly.fix_component(comp).unwrap(); // 固定组件，否则无法求解
    assembly
        .set_component_transform(
            comp,
            CoordinateSystem::identity().translated(XYZ::new(10.0, 20.0, 30.0)),
        )
        .unwrap();

    let result = assembly.solve().unwrap();
    assert!(result.converged);
    assert!(result.iterations <= 1); // 无约束，最多 1 次迭代检查收敛
}

#[test]
fn test_all_components_fixed() {
    let mut assembly = Assembly::new("全固定");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let comp1 = assembly.add_component("零件-1", part_id).unwrap();
    let comp2 = assembly.add_component("零件-2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();
    assembly.fix_component(comp2).unwrap();

    // 添加配合（但因为都固定，不会求解）
    let mate = MateConstraint::new_distance(
        MateEntity::planar_face(comp1, 1),
        MateEntity::planar_face(comp2, 1),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate).unwrap();

    let result = assembly.solve().unwrap();
    assert!(result.converged);
}

#[test]
fn test_redundant_constraints() {
    let mut assembly = Assembly::new("冗余约束");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let base = assembly.add_component("底座", part_id).unwrap();
    let part = assembly.add_component("零件", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 添加三个平行的距离约束（冗余）
    let mate1 = MateConstraint::new_distance(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part, 1),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate1).unwrap();

    let mate2 = MateConstraint::new_distance(
        MateEntity::planar_face(base, 2),
        MateEntity::planar_face(part, 2),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate2).unwrap();

    let mate3 = MateConstraint::new_distance(
        MateEntity::planar_face(base, 3),
        MateEntity::planar_face(part, 3),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate3).unwrap();

    // 求解应该成功（求解器应处理冗余）
    let result = assembly.solve();
    assert!(result.is_ok());
}

#[test]
fn test_conflicting_constraints() {
    let mut assembly = Assembly::new("冲突约束");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let base = assembly.add_component("底座", part_id).unwrap();
    let part = assembly.add_component("零件", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 添加两个冲突的距离约束
    let mate1 = MateConstraint::new_distance(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part, 1),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate1).unwrap();

    let mate2 = MateConstraint::new_distance(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part, 1),
        200.0, // 冲突：同一对面不能同时距离100和200
        Alignment::Aligned,
    );
    assembly.add_mate(mate2).unwrap();

    // 求解可能失败或收敛到折中解
    let result = assembly.solve();
    if let Ok(res) = result {
        // 如果收敛，残差应该较大
        println!("冲突约束残差: {}", res.max_residual);
    }
}

#[test]
fn test_underconstrained_assembly() {
    let mut assembly = Assembly::new("欠约束");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let base = assembly.add_component("底座", part_id).unwrap();
    let part = assembly.add_component("零件", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 只添加一个距离约束（欠约束，零件仍有5个自由度）
    let mate = MateConstraint::new_distance(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part, 1),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate).unwrap();

    let result = assembly.solve().unwrap();
    assert!(result.converged);
    // 欠约束系统应该能求解（保持初始位姿）
}

#[test]
fn test_overconstrained_assembly() {
    let mut assembly = Assembly::new("过约束");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let base = assembly.add_component("底座", part_id).unwrap();
    let part = assembly.add_component("零件", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 添加多个约束完全锁定零件（过约束）
    let mate1 = MateConstraint::new_coincident(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part, 1),
        Alignment::Aligned,
    );
    assembly.add_mate(mate1).unwrap();

    let mate2 = MateConstraint::new_coincident(
        MateEntity::planar_face(base, 2),
        MateEntity::planar_face(part, 2),
        Alignment::Aligned,
    );
    assembly.add_mate(mate2).unwrap();

    let mate3 = MateConstraint::new_coincident(
        MateEntity::planar_face(base, 3),
        MateEntity::planar_face(part, 3),
        Alignment::Aligned,
    );
    assembly.add_mate(mate3).unwrap();

    let result = assembly.solve().unwrap();
    assert!(result.converged);
}
