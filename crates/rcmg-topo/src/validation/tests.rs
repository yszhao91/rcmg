use super::*;
use rcmg_core::XYZ;

#[test]
fn test_manifold_check() {
    let mut brep = BRep::new();

    // 创建两个相邻的三角形
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));
    let v3 = brep.add_vertex(XYZ::new(1.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);

    let e3 = brep.add_edge(v1, v3);
    let e4 = brep.add_edge(v3, v2);
    // e1 是共享边

    let f0 = brep.add_face(vec![e0, e1, e2]);
    let f1 = brep.add_face(vec![e3, e4, e1]);

    let shell = Shell::new(vec![f0, f1]);
    let validator = TopologyValidator::new(&brep);

    assert!(validator.is_manifold(&shell).is_ok());
}

#[test]
fn test_non_manifold_edge() {
    let mut brep = BRep::new();

    // 创建三个共享一条边的三角形（非流形）
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));
    let v3 = brep.add_vertex(XYZ::new(1.5, 1.0, 0.0));
    let v4 = brep.add_vertex(XYZ::new(0.5, -1.0, 0.0));

    // 共享边 e0
    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);

    let e3 = brep.add_edge(v1, v3);
    let e4 = brep.add_edge(v3, v0);

    let e5 = brep.add_edge(v1, v4);
    let e6 = brep.add_edge(v4, v0);

    // 三个面都使用 e0，形成非流形
    let f0 = brep.add_face(vec![e0, e1, e2]);
    // 三张面各自必须先是合法闭环，才能单独验证三面共边的非流形错误。
    let f1 = brep.add_face(vec![e0, e3, e4]);
    let f2 = brep.add_face(vec![e0, e5, e6]); // 使用 e0

    let shell = Shell::new(vec![f0, f1, f2]);
    let validator = TopologyValidator::new(&brep);

    // e0 被三个面使用，应该检测为非流形
    assert!(matches!(
        validator.is_manifold(&shell),
        Err(ValidationError::NonManifoldEdge(_))
    ));
}

#[test]
fn test_closed_shell() {
    let mut brep = BRep::new();

    // 创建单个三角形（开放）
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);

    let f0 = brep.add_face(vec![e0, e1, e2]);

    let shell = Shell::new_closed(vec![f0]);
    let validator = TopologyValidator::new(&brep);

    // 单个三角形不是闭合的
    assert!(matches!(
        validator.is_closed(&shell),
        Err(ValidationError::NotClosed(_))
    ));
}

#[test]
fn test_face_loop_check() {
    let mut brep = BRep::new();

    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);

    let f0 = brep.add_face(vec![e0, e1, e2]);

    let validator = TopologyValidator::new(&brep);
    assert!(validator.check_face_loops(f0).is_ok());
}

#[test]
fn test_validate_shell() {
    let mut brep = BRep::new();

    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);

    let f0 = brep.add_face(vec![e0, e1, e2]);

    let shell = Shell::new(vec![f0]);
    let validator = TopologyValidator::new(&brep);

    assert!(validator.validate_shell(&shell).is_ok());
}

#[test]
fn test_repair_suggestions() {
    let mut brep = BRep::new();

    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);

    let f0 = brep.add_face(vec![e0, e1, e2]);

    let shell = Shell::new_closed(vec![f0]);
    let repairer = TopologyRepairer::new(&mut brep);

    let suggestions = repairer.analyze(&shell);
    // 应该建议填充孔洞
    assert!(!suggestions.is_empty());
}
