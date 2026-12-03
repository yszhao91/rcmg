//! 当前几何约束公共 API 示例。

use rcmg_constraints::GeometricConstraint;
use rcmg_core::XYZ;

fn main() {
    let constraints = [
        (
            "三四五距离",
            GeometricConstraint::Distance {
                point1: XYZ::new(0.0, 0.0, 0.0),
                point2: XYZ::new(3.0, 4.0, 0.0),
                distance: 5.0,
            },
        ),
        (
            "点在 XY 平面",
            GeometricConstraint::PointOnPlane {
                point: XYZ::new(2.0, -1.0, 0.0),
                plane_origin: XYZ::new(0.0, 0.0, 0.0),
                plane_normal: XYZ::new(0.0, 0.0, 1.0),
            },
        ),
        (
            "正交方向",
            GeometricConstraint::Perpendicular {
                vector1: XYZ::new(1.0, 0.0, 0.0),
                vector2: XYZ::new(0.0, 1.0, 0.0),
            },
        ),
        (
            "同心轴",
            GeometricConstraint::Concentric {
                center1: XYZ::new(10.0, 4.0, 0.0),
                center2: XYZ::new(10.0, 4.0, 0.0),
                axis_direction: XYZ::new(0.0, 0.0, 1.0),
            },
        ),
    ];

    println!("RCMG 几何约束残差");
    for (name, constraint) in constraints {
        println!("{name}: {:.6}", constraint.compute_violation());
    }
}
