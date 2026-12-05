use super::*;

#[test]
fn test_from_min_max() {
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    assert_eq!(aabb.min, XYZ::new(-1.0, -1.0, -1.0));
    assert_eq!(aabb.max, XYZ::new(1.0, 1.0, 1.0));
}

#[test]
fn test_from_center_half_extents() {
    let aabb = AABB::from_center_half_extents(XYZ::ZERO, XYZ::new(1.0, 1.0, 1.0));
    assert_eq!(aabb.min, XYZ::new(-1.0, -1.0, -1.0));
    assert_eq!(aabb.max, XYZ::new(1.0, 1.0, 1.0));
}

#[test]
fn test_from_points() {
    let points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 2.0, 3.0),
        XYZ::new(-1.0, -2.0, -3.0),
    ];

    let aabb = AABB::from_points(&points);
    assert_eq!(aabb.min, XYZ::new(-1.0, -2.0, -3.0));
    assert_eq!(aabb.max, XYZ::new(1.0, 2.0, 3.0));
}

#[test]
fn test_center() {
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    assert_eq!(aabb.center(), XYZ::ZERO);
}

#[test]
fn test_contains_point() {
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(aabb.contains_point(XYZ::ZERO));
    assert!(aabb.contains_point(XYZ::new(0.5, 0.5, 0.5)));
    assert!(!aabb.contains_point(XYZ::new(2.0, 0.0, 0.0)));
}

#[test]
fn test_intersects() {
    let aabb1 = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let aabb2 = AABB::from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0));
    let aabb3 = AABB::from_min_max(XYZ::new(2.0, 2.0, 2.0), XYZ::new(3.0, 3.0, 3.0));

    assert!(aabb1.intersects(&aabb2));
    assert!(!aabb1.intersects(&aabb3));
}

#[test]
fn test_union() {
    let aabb1 = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let aabb2 = AABB::from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0));

    let union = aabb1.union(&aabb2);
    assert_eq!(union.min, XYZ::new(-1.0, -1.0, -1.0));
    assert_eq!(union.max, XYZ::new(2.0, 2.0, 2.0));
}

#[test]
fn test_volume() {
    let aabb = AABB::from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 3.0, 4.0));
    assert_eq!(aabb.volume(), 24.0);
}

#[test]
fn test_closest_point() {
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    assert_eq!(aabb.closest_point(XYZ::ZERO), XYZ::ZERO);
    assert_eq!(
        aabb.closest_point(XYZ::new(2.0, 2.0, 2.0)),
        XYZ::new(1.0, 1.0, 1.0)
    );
    assert_eq!(
        aabb.closest_point(XYZ::new(-2.0, -2.0, -2.0)),
        XYZ::new(-1.0, -1.0, -1.0)
    );
}

#[test]
fn test_intersect_ray() {
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));

    let ray_origin = XYZ::new(-5.0, 0.0, 0.0);
    let ray_dir = XYZ::new(1.0, 0.0, 0.0);

    let t = aabb.intersect_ray(ray_origin, ray_dir);
    assert!(t.is_some());
    assert!((t.unwrap() - 4.0).abs() < 1e-5);
}
