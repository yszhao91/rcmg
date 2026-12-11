use super::*;

#[test]
fn test_shell_creation() {
    let shell = Shell::new(vec![0, 1, 2]);
    assert_eq!(shell.face_count(), 3);
    assert!(!shell.is_closed);
}

#[test]
fn test_closed_shell() {
    let shell = Shell::new_closed(vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(shell.face_count(), 6);
    assert!(shell.is_closed);
}

#[test]
fn test_add_face() {
    let mut shell = Shell::new(vec![0, 1]);
    shell.add_face(2);
    assert_eq!(shell.face_count(), 3);
}

#[test]
fn test_contains_face() {
    let shell = Shell::new(vec![0, 1, 2]);
    assert!(shell.contains_face(1));
    assert!(!shell.contains_face(3));
}

#[test]
fn test_boundary_edges() {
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
    let boundary = shell.boundary_edges(&brep).unwrap();

    // 边界边应该是 e0, e2, e3, e4（不包括共享边 e1）
    assert_eq!(boundary.len(), 4);
}

#[test]
fn test_shell_area() {
    let mut brep = BRep::new();

    // 创建单位正方形
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(1.0, 1.0, 0.0));
    let v3 = brep.add_vertex(XYZ::new(0.0, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v3);
    let e3 = brep.add_edge(v3, v0);

    let f0 = brep.add_face(vec![e0, e1, e2, e3]);

    let shell = Shell::new(vec![f0]);
    let area = shell.area(&brep).unwrap();

    // 单位正方形面积应该接近 1.0
    assert!((area - 1.0).abs() < 0.1);
}

#[test]
fn test_shell_centroid() {
    let mut brep = BRep::new();

    // 创建单位正方形
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(1.0, 1.0, 0.0));
    let v3 = brep.add_vertex(XYZ::new(0.0, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v3);
    let e3 = brep.add_edge(v3, v0);

    let f0 = brep.add_face(vec![e0, e1, e2, e3]);

    let shell = Shell::new(vec![f0]);
    let centroid = shell.centroid(&brep).unwrap();

    // 质心应该在 (0.5, 0.5, 0.0)
    assert!((centroid.x - 0.5).abs() < 0.1);
    assert!((centroid.y - 0.5).abs() < 0.1);
    assert!(centroid.z.abs() < 0.1);
}
