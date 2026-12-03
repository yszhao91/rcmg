//! 装配系统集成测试
//!
//! 展示完整的装配建模工作流

use rcmg_cad::assembly::tree::NodeId;
use rcmg_cad::assembly::*;
use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

#[test]
fn test_assembly_basic_workflow() {
    // 1. 创建装配体
    let mut assembly = Assembly::new("机械臂装配体");

    // 2. 添加零件到零件库
    let base_part_id = PartId::new(1);
    let arm_part_id = PartId::new(2);
    let gripper_part_id = PartId::new(3);

    assembly.add_part_to_library(base_part_id, PartReference::external("base.step"));
    assembly.add_part_to_library(arm_part_id, PartReference::external("arm.step"));
    assembly.add_part_to_library(gripper_part_id, PartReference::external("gripper.step"));

    // 3. 添加零件实例
    let base = assembly.add_component("底座-1", base_part_id).unwrap();
    let arm1 = assembly.add_component("臂1-1", arm_part_id).unwrap();
    let arm2 = assembly.add_component("臂2-1", arm_part_id).unwrap();
    let gripper = assembly.add_component("夹爪-1", gripper_part_id).unwrap();

    // 4. 固定底座
    assembly.fix_component(base).unwrap();

    // 5. 设置初始位姿
    assembly
        .set_component_transform(
            arm1,
            CoordinateSystem::identity().translated(XYZ::new(0.0, 0.0, 100.0)),
        )
        .unwrap();

    assembly
        .set_component_transform(
            arm2,
            CoordinateSystem::identity().translated(XYZ::new(0.0, 0.0, 200.0)),
        )
        .unwrap();

    assembly
        .set_component_transform(
            gripper,
            CoordinateSystem::identity().translated(XYZ::new(0.0, 0.0, 300.0)),
        )
        .unwrap();

    // 6. 添加配合约束
    // 底座与臂1：同轴配合
    let mate1 = MateConstraint::new_concentric(
        MateEntity::cylindrical_face(base, 1),
        MateEntity::cylindrical_face(arm1, 1),
        Alignment::Aligned,
    )
    .with_name("底座-臂1同轴");

    assembly.add_mate(mate1).unwrap();

    // 臂1与臂2：铰链配合
    let mate2 = MateConstraint::new_hinge(
        MateEntity::planar_face(arm1, 2),
        MateEntity::planar_face(arm2, 2),
        MateEntity::axis(arm1, 3),
        Some((-1.57, 1.57)), // ±90度
    )
    .with_name("臂1-臂2铰链");

    assembly.add_mate(mate2).unwrap();

    // 臂2与夹爪：距离配合
    let mate3 = MateConstraint::new_distance(
        MateEntity::planar_face(arm2, 3),
        MateEntity::planar_face(gripper, 1),
        50.0, // 50mm间距
        Alignment::Aligned,
    )
    .with_name("臂2-夹爪距离");

    assembly.add_mate(mate3).unwrap();

    // 7. 验证装配体状态
    let stats = assembly.get_statistics();
    assert_eq!(stats.total_components, 4);
    assert_eq!(stats.total_mates, 3);
    assert_eq!(stats.fixed_components, 1);

    // 8. 求解装配体
    let result = assembly.solve().unwrap();
    println!(
        "求解结果: 收敛={}, 迭代次数={}, 残差={}",
        result.converged, result.iterations, result.max_residual
    );

    // 9. 获取组件位姿
    let arm1_transform = assembly.get_component_transform(arm1).unwrap();
    println!("臂1位置: {:?}", arm1_transform.origin);

    // 10. 检查干涉（暂时跳过，需要 STEP 加载功能）
    // let interferences = assembly.check_interference().unwrap();
    // assert_eq!(interferences.len(), 0, "不应有干涉");
}

#[test]
fn test_assembly_mate_types() {
    let mut assembly = Assembly::new("配合类型测试");

    let part_id = PartId::new(100);
    assembly.add_part_to_library(part_id, PartReference::external("test.step"));

    let comp1 = assembly.add_component("组件1", part_id).unwrap();
    let comp2 = assembly.add_component("组件2", part_id).unwrap();

    assembly.fix_component(comp1).unwrap();

    // 测试标准配合
    let coincident = MateConstraint::new_coincident(
        MateEntity::planar_face(comp1, 1),
        MateEntity::planar_face(comp2, 1),
        Alignment::Aligned,
    );
    assert_eq!(coincident.constrained_dof(), 3);

    let concentric = MateConstraint::new_concentric(
        MateEntity::cylindrical_face(comp1, 2),
        MateEntity::cylindrical_face(comp2, 2),
        Alignment::Aligned,
    );
    assert_eq!(concentric.constrained_dof(), 4);

    let distance = MateConstraint::new_distance(
        MateEntity::planar_face(comp1, 3),
        MateEntity::planar_face(comp2, 3),
        100.0,
        Alignment::Aligned,
    );
    assert_eq!(distance.constrained_dof(), 3);

    // 测试机械配合
    let gear = MateConstraint::new_gear(
        MateEntity::axis(comp1, 1),
        MateEntity::axis(comp2, 1),
        2.0, // 传动比
        false,
    );
    assert_eq!(gear.constrained_dof(), 1);

    let hinge = MateConstraint::new_hinge(
        MateEntity::planar_face(comp1, 4),
        MateEntity::planar_face(comp2, 4),
        MateEntity::axis(comp1, 2),
        Some((-core::f32::consts::PI, core::f32::consts::PI)),
    );
    assert_eq!(hinge.constrained_dof(), 5);

    let screw = MateConstraint::new_screw(
        MateEntity::cylindrical_face(comp1, 5),
        MateEntity::cylindrical_face(comp2, 5),
        MateEntity::axis(comp1, 3),
        2.0,  // 螺距
        true, // 右旋
    );
    assert_eq!(screw.constrained_dof(), 5);

    println!("所有配合类型测试通过！");
}

#[test]
fn test_assembly_tree() {
    let mut assembly = Assembly::new("装配树测试");

    let part_id = PartId::new(200);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    // 添加组件到根装配体
    let comp1 = assembly.add_component("零件1", part_id).unwrap();
    let _comp2 = assembly.add_component("零件2", part_id).unwrap();
    let _comp3 = assembly.add_component("零件3", part_id).unwrap();

    // 验证装配树
    let all_components = assembly.tree.get_all_components();
    assert_eq!(all_components.len(), 3);

    // 验证可以找到组件
    let comp1_path = assembly.tree.find_node(NodeId::Component(comp1));
    assert!(comp1_path.is_some());

    println!("装配树测试通过！");
}

#[test]
fn test_dof_analysis() {
    let mut assembly = Assembly::new("自由度分析测试");

    let part_id = PartId::new(300);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let comp1 = assembly.add_component("组件1", part_id).unwrap();
    let comp2 = assembly.add_component("组件2", part_id).unwrap();

    // 固定一个组件
    assembly.fix_component(comp1).unwrap();

    // 创建求解器并分析自由度
    let solver = AssemblySolver::new();
    let dof_analysis = solver.analyze_dof(&assembly).unwrap();

    // 1个固定组件，1个可动组件 = 6个自由度
    assert_eq!(dof_analysis.total_dof, 6);
    assert_eq!(dof_analysis.constrained_dof, 0);
    assert_eq!(dof_analysis.remaining_dof, 6);
    assert_eq!(dof_analysis.status, DOFStatus::UnderConstrained(6));

    // 添加重合配合（移除3个自由度）
    let mate = MateConstraint::new_coincident(
        MateEntity::planar_face(comp1, 1),
        MateEntity::planar_face(comp2, 1),
        Alignment::Aligned,
    );
    assembly.add_mate(mate).unwrap();

    let dof_analysis2 = solver.analyze_dof(&assembly).unwrap();
    assert_eq!(dof_analysis2.constrained_dof, 3);
    assert_eq!(dof_analysis2.remaining_dof, 3);

    println!("自由度分析测试通过！");
}

#[test]
fn test_component_properties() {
    let mut assembly = Assembly::new("组件属性测试");

    let part_id = PartId::new(400);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));

    let comp = assembly.add_component("测试组件", part_id).unwrap();

    // 设置组件属性
    {
        let component = assembly.get_component_mut(comp).unwrap();
        component.add_property("材料", "铝合金");
        component.add_property("供应商", "ABC公司");
        component.add_property("成本", "150.00");

        // 设置质量属性
        component.set_mass_properties(
            2.5,                                           // 2.5kg
            XYZ::new(0.0, 0.0, 50.0),                      // 质心
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], // 惯性矩阵
        );
    }

    // 验证属性
    let component = assembly.get_component(comp).unwrap();
    assert_eq!(component.get_property("材料"), Some("铝合金"));
    assert_eq!(component.get_property("供应商"), Some("ABC公司"));
    assert_eq!(component.mass, Some(2.5));

    println!("组件属性测试通过！");
}

#[test]
fn test_assembly_configurations() {
    let mut assembly = Assembly::new("配置测试");

    // 创建多个配置
    let config1 = assembly.create_configuration("默认配置");
    let _config2 = assembly.create_configuration("展开配置");
    let _config3 = assembly.create_configuration("收起配置");

    // 激活配置
    assembly.activate_configuration(config1).unwrap();

    let active = assembly.get_active_configuration();
    assert!(active.is_some());
    assert_eq!(active.unwrap().name, "默认配置");

    println!("配置测试通过！");
}
