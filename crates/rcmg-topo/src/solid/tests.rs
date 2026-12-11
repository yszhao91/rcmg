use super::*;
use crate::shell::Shell;

#[test]
fn test_solid_creation() {
    let solid = Solid::new(0);
    assert_eq!(solid.outer_shell, 0);
    assert_eq!(solid.inner_shells.len(), 0);
}

#[test]
fn test_add_cavity() {
    let mut solid = Solid::new(0);
    solid.add_cavity(1);
    solid.add_cavity(2);
    assert_eq!(solid.inner_shells.len(), 2);
}

#[test]
fn test_all_shells() {
    let mut solid = Solid::new(0);
    solid.add_cavity(1);
    solid.add_cavity(2);

    let shells = solid.all_shells();
    assert_eq!(shells.len(), 3);
    assert_eq!(shells[0], 0);
    assert_eq!(shells[1], 1);
    assert_eq!(shells[2], 2);
}

#[test]
fn test_solid_validate() {
    let mut brep = BRep::new();

    // 创建简单的四面体（闭合）
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));
    let v3 = brep.add_vertex(XYZ::new(0.5, 0.5, 1.0));

    // 底面
    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);
    let f0 = brep.add_face(vec![e0, e1, e2]);

    // 前面
    let e3 = brep.add_edge(v0, v3);
    let e4 = brep.add_edge(v3, v1);
    let f1 = brep.add_face(vec![e0, e3, e4]);

    // 右面
    let e5 = brep.add_edge(v1, v3);
    let e6 = brep.add_edge(v3, v2);
    let f2 = brep.add_face(vec![e1, e5, e6]);

    // 后面
    let e7 = brep.add_edge(v2, v3);
    let e8 = brep.add_edge(v3, v0);
    let f3 = brep.add_face(vec![e2, e7, e8]);

    // 注意：这个 Shell 实际上不是完全闭合的（边没有正确共享）
    // 所以我们不声明为闭合
    let shell = Shell::new(vec![f0, f1, f2, f3]);
    let shells = vec![shell];

    let solid = Solid::new(0);
    // 验证应该失败，因为 Shell 没有声明为闭合
    assert!(!solid.validate(&shells, &brep));
}

#[test]
fn test_solid_volume() {
    let mut brep = BRep::new();

    // 创建单位立方体
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(1.0, 1.0, 0.0));
    let v3 = brep.add_vertex(XYZ::new(0.0, 1.0, 0.0));
    let v4 = brep.add_vertex(XYZ::new(0.0, 0.0, 1.0));
    let v5 = brep.add_vertex(XYZ::new(1.0, 0.0, 1.0));
    let v6 = brep.add_vertex(XYZ::new(1.0, 1.0, 1.0));
    let v7 = brep.add_vertex(XYZ::new(0.0, 1.0, 1.0));

    // 底面
    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v3);
    let e3 = brep.add_edge(v3, v0);
    let f0 = brep.add_face(vec![e0, e1, e2, e3]);

    // 顶面
    let e4 = brep.add_edge(v4, v5);
    let e5 = brep.add_edge(v5, v6);
    let e6 = brep.add_edge(v6, v7);
    let e7 = brep.add_edge(v7, v4);
    let f1 = brep.add_face(vec![e4, e5, e6, e7]);

    let shell = Shell::new_closed(vec![f0, f1]);
    let shells = vec![shell];

    let solid = Solid::new(0);
    // 原“两面立方体”输入保留，现作为闭合误判负控；真实六面立方体另有解析回归。
    assert!(matches!(
        solid.volume(&shells, &brep),
        Err(crate::BRepOperationError::NotClosedBoundary)
    ));
}
