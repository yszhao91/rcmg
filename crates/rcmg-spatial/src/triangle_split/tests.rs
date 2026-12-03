use super::*;

#[test]
fn test_split_triangle_all_front() {
    let triangle = Triangle::new(
        XYZ::new(0.0, 0.0, 1.0),
        XYZ::new(1.0, 0.0, 1.0),
        XYZ::new(0.0, 1.0, 1.0),
    );

    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();
    let result = split_triangle(&triangle, &plane, 1e-6).unwrap();

    assert_eq!(result.front.len(), 1);
    assert_eq!(result.back.len(), 0);
}

#[test]
fn test_split_triangle_all_back() {
    let triangle = Triangle::new(
        XYZ::new(0.0, 0.0, -1.0),
        XYZ::new(1.0, 0.0, -1.0),
        XYZ::new(0.0, 1.0, -1.0),
    );

    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();
    let result = split_triangle(&triangle, &plane, 1e-6).unwrap();

    assert_eq!(result.front.len(), 0);
    assert_eq!(result.back.len(), 1);
}

#[test]
fn test_split_triangle_coplanar() {
    let triangle = Triangle::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    );

    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();
    let result = split_triangle(&triangle, &plane, 1e-6).unwrap();

    assert_eq!(result.front.len(), 1);
    assert_eq!(result.back.len(), 0);
}

#[test]
fn test_split_triangle_spanning() {
    let triangle = Triangle::new(
        XYZ::new(0.0, 0.0, -1.0),
        XYZ::new(1.0, 0.0, 1.0),
        XYZ::new(0.0, 1.0, 1.0),
    );

    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();
    let result = split_triangle(&triangle, &plane, 1e-6).unwrap();

    // 应该产生前侧和后侧的三角形
    assert!(!result.front.is_empty());
    assert!(!result.back.is_empty());
}

#[test]
fn test_intersect_segment_plane() {
    let p0 = XYZ::new(0.0, 0.0, -1.0);
    let p1 = XYZ::new(0.0, 0.0, 1.0);
    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();

    let intersection = intersect_segment_plane(p0, p1, &plane).unwrap();
    assert!(intersection.is_some());

    let int_point = intersection.unwrap();
    assert!((int_point.x - 0.0).abs() < 1e-5);
    assert!((int_point.y - 0.0).abs() < 1e-5);
    assert!((int_point.z - 0.0).abs() < 1e-5);
}

#[test]
fn test_intersect_segment_plane_no_intersection() {
    let p0 = XYZ::new(0.0, 0.0, 1.0);
    let p1 = XYZ::new(0.0, 0.0, 2.0);
    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();

    let intersection = intersect_segment_plane(p0, p1, &plane).unwrap();
    assert!(intersection.is_none());
}

#[test]
fn test_split_triangle_one_vertex_on_plane() {
    // 一个顶点在平面上，其他两个在前侧
    let triangle = Triangle::new(
        XYZ::new(0.0, 0.0, 0.0), // 在平面上
        XYZ::new(1.0, 0.0, 1.0), // 前侧
        XYZ::new(0.0, 1.0, 1.0), // 前侧
    );

    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();
    let result = split_triangle(&triangle, &plane, 1e-6).unwrap();

    // 一个顶点在平面上时，不会产生分割
    assert_eq!(result.front.len() + result.back.len(), 1);
}

#[test]
fn test_split_triangle_two_vertices_on_plane() {
    // 两个顶点在平面上，一个在前侧
    let triangle = Triangle::new(
        XYZ::new(0.0, 0.0, 0.0), // 在平面上
        XYZ::new(1.0, 0.0, 0.0), // 在平面上
        XYZ::new(0.5, 0.5, 1.0), // 前侧
    );

    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();
    let result = split_triangle(&triangle, &plane, 1e-6).unwrap();

    // 两个顶点在平面上时，不会产生分割
    assert_eq!(result.front.len() + result.back.len(), 1);
}

#[test]
fn test_split_triangle_degenerate() {
    // 退化三角形（三个顶点共线）
    let triangle = Triangle::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();
    // 严格共线没有支撑面，不能借共面归属伪装成合法三角形。
    assert_eq!(
        split_triangle(&triangle, &plane, 1e-6).unwrap_err(),
        PlaneBspBuildError::InvalidPrimitive
    );
}

#[test]
fn test_intersect_segment_plane_parallel() {
    // 线段平行于平面
    let p0 = XYZ::new(0.0, 0.0, 1.0);
    let p1 = XYZ::new(1.0, 0.0, 1.0);
    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();

    let intersection = intersect_segment_plane(p0, p1, &plane).unwrap();
    assert!(intersection.is_none());
}

#[test]
fn test_intersect_segment_plane_endpoint_on_plane() {
    // 线段端点在平面上
    let p0 = XYZ::new(0.0, 0.0, 0.0); // 在平面上
    let p1 = XYZ::new(0.0, 0.0, 1.0); // 前侧
    let plane = BspPlane::new(XYZ::new(0.0, 0.0, 1.0), 0.0).unwrap();

    let intersection = intersect_segment_plane(p0, p1, &plane).unwrap();
    assert!(intersection.is_some());

    let int_point = intersection.unwrap();
    assert!((int_point.x - 0.0).abs() < 1e-5);
    assert!((int_point.y - 0.0).abs() < 1e-5);
    assert!((int_point.z - 0.0).abs() < 1e-5);
}
