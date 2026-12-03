use rcmg_cad::assembly::*;

#[test]
fn test_mixed_mate_types() {
    let mut assembly = Assembly::new("混合配合");
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let base = assembly.add_component("底座", part_id).unwrap();
    let part1 = assembly.add_component("零件1", part_id).unwrap();
    let part2 = assembly.add_component("零件2", part_id).unwrap();

    assembly.fix_component(base).unwrap();

    // 混合使用不同类型的配合
    let mate1 = MateConstraint::new_distance(
        MateEntity::planar_face(base, 1),
        MateEntity::planar_face(part1, 1),
        100.0,
        Alignment::Aligned,
    );
    assembly.add_mate(mate1).unwrap();

    let mate2 = MateConstraint::new_angle(
        MateEntity::planar_face(base, 2),
        MateEntity::planar_face(part1, 2),
        1.57, // 90度
        Alignment::Aligned,
    );
    assembly.add_mate(mate2).unwrap();

    let mate3 = MateConstraint::new_concentric(
        MateEntity::cylindrical_face(part1, 3),
        MateEntity::cylindrical_face(part2, 1),
        Alignment::Aligned,
    );
    assembly.add_mate(mate3).unwrap();

    let result = assembly.solve().unwrap();
    assert!(result.converged);
}
