//! 当前凸体碰撞公共 API 示例。

use rcmg_collision::{GJK, Polygon2D, SAT};
use rcmg_core::XYZ;
use rcmg_geometry::{AABB, Point3, Sphere};

fn main() {
    let first = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let touching = Sphere::new(Point3::new(1.5, 0.0, 0.0), 1.0);
    let separated = Sphere::new(Point3::new(3.0, 0.0, 0.0), 1.0);
    println!("球体相交: {}", GJK::intersects(&first, &touching));
    println!("球体分离: {}", !GJK::intersects(&first, &separated));

    let first_box = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let second_box = AABB::from_min_max(XYZ::new(0.5, -1.0, -1.0), XYZ::new(2.5, 1.0, 1.0));
    println!("包围盒相交: {}", GJK::intersects(&first_box, &second_box));

    let triangle = Polygon2D::new(vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(1.0, 2.0, 0.0),
    ]);
    let shifted = Polygon2D::new(vec![
        XYZ::new(1.0, 0.5, 0.0),
        XYZ::new(3.0, 0.5, 0.0),
        XYZ::new(2.0, 2.5, 0.0),
    ]);
    let sat = SAT::intersects_2d(&triangle, &shifted);
    println!("二维三角形相交: {}, 深度: {:.4}", sat.intersects, sat.depth);
}
