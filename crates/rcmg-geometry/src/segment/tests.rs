use super::*;

#[test]
fn test_segment2_creation() {
    let seg = Segment2::new(Point2::new(0.0, 0.0), Point2::new(3.0, 4.0));
    assert_eq!(seg.start, Point2::new(0.0, 0.0));
    assert_eq!(seg.end, Point2::new(3.0, 4.0));
}

#[test]
fn test_segment2_length() {
    let seg = Segment2::new(Point2::new(0.0, 0.0), Point2::new(3.0, 4.0));
    assert_eq!(seg.length(), 5.0);
    assert_eq!(seg.length_squared(), 25.0);
}

#[test]
fn test_segment2_midpoint() {
    let seg = Segment2::new(Point2::new(0.0, 0.0), Point2::new(4.0, 6.0));
    let mid = seg.midpoint();
    assert_eq!(mid, Point2::new(2.0, 3.0));
}

#[test]
fn test_segment2_point_at() {
    let seg = Segment2::new(Point2::new(0.0, 0.0), Point2::new(4.0, 0.0));
    assert_eq!(seg.point_at(0.0), Point2::new(0.0, 0.0));
    assert_eq!(seg.point_at(0.5), Point2::new(2.0, 0.0));
    assert_eq!(seg.point_at(1.0), Point2::new(4.0, 0.0));
}

#[test]
fn test_segment2_closest_point() {
    let seg = Segment2::new(Point2::new(0.0, 0.0), Point2::new(4.0, 0.0));

    // 点在线段上
    let p1 = Point2::new(2.0, 0.0);
    assert_eq!(seg.closest_point(&p1), Point2::new(2.0, 0.0));

    // 点在起点之前
    let p2 = Point2::new(-1.0, 1.0);
    assert_eq!(seg.closest_point(&p2), Point2::new(0.0, 0.0));

    // 点在终点之后
    let p3 = Point2::new(5.0, 1.0);
    assert_eq!(seg.closest_point(&p3), Point2::new(4.0, 0.0));

    // 点在线段旁边
    let p4 = Point2::new(2.0, 3.0);
    assert_eq!(seg.closest_point(&p4), Point2::new(2.0, 0.0));
}

#[test]
fn test_segment2_distance_to_point() {
    let seg = Segment2::new(Point2::new(0.0, 0.0), Point2::new(4.0, 0.0));

    let p = Point2::new(2.0, 3.0);
    assert_eq!(seg.distance_to_point(&p), 3.0);
}

#[test]
fn test_segment3_creation() {
    let seg = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(3.0, 4.0, 0.0));
    assert_eq!(seg.start, Point3::new(0.0, 0.0, 0.0));
    assert_eq!(seg.end, Point3::new(3.0, 4.0, 0.0));
}

#[test]
fn test_segment3_length() {
    let seg = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(3.0, 4.0, 0.0));
    assert_eq!(seg.length(), 5.0);
    assert_eq!(seg.length_squared(), 25.0);
}

#[test]
fn test_segment3_midpoint() {
    let seg = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 6.0, 8.0));
    let mid = seg.midpoint();
    assert_eq!(mid, Point3::new(2.0, 3.0, 4.0));
}

#[test]
fn test_segment3_point_at() {
    let seg = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 0.0, 0.0));
    assert_eq!(seg.point_at(0.0), Point3::new(0.0, 0.0, 0.0));
    assert_eq!(seg.point_at(0.5), Point3::new(2.0, 0.0, 0.0));
    assert_eq!(seg.point_at(1.0), Point3::new(4.0, 0.0, 0.0));
}

#[test]
fn test_segment3_closest_point() {
    let seg = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 0.0, 0.0));

    // 点在线段上
    let p1 = Point3::new(2.0, 0.0, 0.0);
    assert_eq!(seg.closest_point(&p1), Point3::new(2.0, 0.0, 0.0));

    // 点在起点之前
    let p2 = Point3::new(-1.0, 1.0, 0.0);
    assert_eq!(seg.closest_point(&p2), Point3::new(0.0, 0.0, 0.0));

    // 点在终点之后
    let p3 = Point3::new(5.0, 1.0, 0.0);
    assert_eq!(seg.closest_point(&p3), Point3::new(4.0, 0.0, 0.0));

    // 点在线段旁边
    let p4 = Point3::new(2.0, 3.0, 0.0);
    assert_eq!(seg.closest_point(&p4), Point3::new(2.0, 0.0, 0.0));
}

#[test]
fn test_segment3_distance_to_point() {
    let seg = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 0.0, 0.0));

    let p = Point3::new(2.0, 3.0, 0.0);
    assert_eq!(seg.distance_to_point(&p), 3.0);
}

#[test]
fn test_segment3_distance_to_segment() {
    // 平行线段
    let seg1 = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 0.0, 0.0));
    let seg2 = Segment3::new(Point3::new(0.0, 3.0, 0.0), Point3::new(4.0, 3.0, 0.0));
    assert_eq!(seg1.distance_to_segment(&seg2), 3.0);

    // 相交线段（距离为 0）
    let seg3 = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 0.0, 0.0));
    let seg4 = Segment3::new(Point3::new(2.0, -1.0, 0.0), Point3::new(2.0, 1.0, 0.0));
    assert!((seg3.distance_to_segment(&seg4) - 0.0).abs() < 1e-6);
}

#[test]
fn test_segment2_reversed() {
    let seg = Segment2::new(Point2::new(0.0, 0.0), Point2::new(3.0, 4.0));
    let rev = seg.reversed();
    assert_eq!(rev.start, Point2::new(3.0, 4.0));
    assert_eq!(rev.end, Point2::new(0.0, 0.0));
}

#[test]
fn test_segment3_reversed() {
    let seg = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(3.0, 4.0, 5.0));
    let rev = seg.reversed();
    assert_eq!(rev.start, Point3::new(3.0, 4.0, 5.0));
    assert_eq!(rev.end, Point3::new(0.0, 0.0, 0.0));
}
