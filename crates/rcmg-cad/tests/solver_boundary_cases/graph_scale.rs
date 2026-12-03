use rcmg_cad::assembly::*;

#[test]
fn test_circular_dependency() {
    let mut assembly = Assembly::new("循环依赖");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let part1 = assembly.add_component("零件1", part_id).unwrap();
    let part2 = assembly.add_component("零件2", part_id).unwrap();
    let part3 = assembly.add_component("零件3", part_id).unwrap();

    assembly.fix_component(part1).unwrap();

    // 创建循环：1->2, 2->3, 3->2
    let mate1 = MateConstraint::new_distance(
        MateEntity::planar_face(part1, 1),
        MateEntity::planar_face(part2, 1),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate1).unwrap();

    let mate2 = MateConstraint::new_distance(
        MateEntity::planar_face(part2, 2),
        MateEntity::planar_face(part3, 1),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate2).unwrap();

    let mate3 = MateConstraint::new_distance(
        MateEntity::planar_face(part3, 2),
        MateEntity::planar_face(part2, 3),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate3).unwrap();

    // 求解器应该能处理循环依赖
    let result = assembly.solve();
    assert!(result.is_ok());
}

#[test]
fn test_large_scale_assembly() {
    let mut assembly = Assembly::new("大规模装配");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    // 创建链式装配（250个零件），验证迭代轮数不随链长线性增长。
    let mut components = Vec::new();
    for i in 0..250 {
        let comp = assembly
            .add_component(format!("零件-{}", i), part_id)
            .unwrap();
        components.push(comp);
    }

    assembly.fix_component(components[0]).unwrap();

    // 添加链式配合
    for i in 0..249 {
        let mate = MateConstraint::new_distance(
            MateEntity::planar_face(components[i], 1),
            MateEntity::planar_face(components[i + 1], 1),
            10.0,
            Alignment::Aligned,
        );
        assembly.add_mate(mate).unwrap();
    }

    let result = assembly.solve().unwrap();
    assert!(
        result.converged,
        "大规模装配未收敛：iterations={}, residual={}, effective_tolerance={}",
        result.iterations, result.max_residual, result.tolerance.effective
    );
    assert!(result.max_residual <= result.tolerance.effective);
    assert!(result.tolerance.numerical_floor > result.tolerance.requested_absolute);
    assert!(result.iterations <= 2, "链式传播不应反复扫描全装配体");
    println!("大规模装配: {} 次迭代", result.iterations);
}
