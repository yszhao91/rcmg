//! 无限平面核的独立解析合同；角度与长度单位分离。
use rcmg_core::XYZ;
use rcmg_geometry::{
    Line3, Plane,
    intersection::{
        PlanePlaneError, PlanePlaneRelation, plane_plane_checked, plane_plane_equations_checked,
    },
};

#[test]
fn parallel_coincident_and_invalid_planes_are_distinct() {
    let xy = Plane::<f64>::xy();
    let opposite = Plane::new(XYZ::new(4.0, 7.0, 0.0), -XYZ::Z);
    assert_eq!(
        plane_plane_checked(&xy, &opposite, 1e-12, 1e-12),
        Ok(PlanePlaneRelation::Coincident)
    );
    let shifted = Plane::new(XYZ::new(0.0, 0.0, 0.1), XYZ::Z);
    assert_eq!(
        plane_plane_checked(&xy, &shifted, 1e-3, 1e-12),
        Ok(PlanePlaneRelation::Parallel)
    );
    let zero = Plane {
        origin: XYZ::ZERO,
        normal: XYZ::ZERO,
    };
    assert_eq!(
        plane_plane_checked(&xy, &zero, 1e-12, 1e-12),
        Err(PlanePlaneError::DegenerateNormal)
    );
    assert_eq!(
        plane_plane_checked(&xy, &shifted, f64::NAN, 1e-12),
        Err(PlanePlaneError::InvalidTolerance)
    );
    let bad = Plane {
        origin: XYZ::new(f64::INFINITY, 0.0, 0.0),
        normal: XYZ::Z,
    };
    assert_eq!(
        plane_plane_checked(&xy, &bad, 1e-12, 1e-12),
        Err(PlanePlaneError::NonFiniteGeometry)
    );
}

#[test]
fn translated_oblique_planes_obey_both_equations_at_unbounded_parameters() {
    // x+y=7，y+z=11 → (7-t,t,11-t)，任意t，不是固定长度线段。
    let a = Plane {
        origin: XYZ::new(7.0_f64, 0.0, 0.0),
        normal: XYZ::new(1.0, 1.0, 0.0),
    };
    let b = Plane {
        origin: XYZ::new(0.0, 0.0, 11.0),
        normal: XYZ::new(0.0, 1.0, 1.0),
    };
    let PlanePlaneRelation::Line(line) = plane_plane_checked(&a, &b, 1e-10, 1e-12).unwrap() else {
        panic!("应为无限线");
    };
    assert!((line.direction.length() - 1.0).abs() < 1e-14);
    for t in [-1e6, -2000.0, 0.0, 2000.0, 1e6] {
        let p = line.point_at(t);
        assert!((p.x + p.y - 7.0).abs() < 1e-9);
        assert!((p.y + p.z - 11.0).abs() < 1e-9);
    }
}

#[test]
fn extreme_normal_scales_preserve_the_same_support() {
    for scale in [1e-250_f64, 1.0, 1e250] {
        let x = Plane {
            origin: XYZ::new(3.0, 0.0, 0.0),
            normal: XYZ::new(scale, 0.0, 0.0),
        };
        let z = Plane {
            origin: XYZ::new(0.0, 0.0, 4.0),
            normal: XYZ::new(0.0, 0.0, -scale),
        };
        let PlanePlaneRelation::Line(line) = plane_plane_checked(&x, &z, 0.0, 0.0).unwrap() else {
            panic!("应为无限线");
        };
        assert_eq!(line.origin, XYZ::new(3.0, 0.0, 4.0));
    }
    // 默认的旧Line3仍为f32；新增f64使用同一类型，而不是另一套直线包装。
    let legacy: Line3 = Line3::new(XYZ::ZERO, XYZ::X);
    let native: Line3<f64> = Line3::new(XYZ::ZERO, XYZ::Y);
    let _: f32 = legacy.point_at(2.0).x;
    let _: f64 = native.point_at(2.0).y;
}

#[test]
fn small_but_nonzero_angle_is_not_lost_to_squared_norm_underflow() {
    let a = Plane::<f64>::xy();
    let b = Plane {
        origin: XYZ::new(1.0, 0.0, 0.0),
        normal: XYZ::new(1e-150, 0.0, 1.0),
    };
    let PlanePlaneRelation::Line(line) = plane_plane_checked(&a, &b, 0.0, 0.0).unwrap() else {
        panic!("非零夹角不能因平方下溢被当平行");
    };
    assert!((line.origin.x - 1.0).abs() < 1e-14);
    assert_eq!(line.origin.z, 0.0);
    assert_eq!(
        plane_plane_checked(&a, &b, 1e-200, 1e-100),
        Ok(PlanePlaneRelation::Parallel)
    );
}

#[test]
fn coefficient_adapter_scales_offsets_with_the_normals() {
    for scale in [1e-250_f64, 1.0, 1e250] {
        let result = plane_plane_equations_checked(
            (XYZ::X * scale, 3.0 * scale),
            (-XYZ::Z * scale, -4.0 * scale),
            0.0,
            0.0,
        )
        .unwrap();
        let PlanePlaneRelation::Line(line) = result else {
            panic!("应为无限线");
        };
        assert!((line.origin.x - 3.0).abs() < 1e-14);
        assert!((line.origin.z - 4.0).abs() < 1e-14);
    }
}

#[test]
fn coefficient_normalization_avoids_a_spurious_intermediate_overflow() {
    // 单位化常数为1.6e308/sqrt(1.08)，仍为有限f64；先除最大分量.6会溢出。
    // .6x+.6y+.6z=1.6e308 与 x-y=0，存在有限解x=y=1.6e308/1.2,z=0。
    let result = plane_plane_equations_checked(
        (XYZ::new(0.6_f64, 0.6, 0.6), 1.6e308),
        (XYZ::new(1.0, -1.0, 0.0), 0.0),
        0.0,
        0.0,
    )
    .unwrap();
    let PlanePlaneRelation::Line(line) = result else {
        panic!("存在有限交线");
    };
    assert!(line.origin.x.is_finite() && line.origin.y.is_finite() && line.origin.z.is_finite());
    assert!((line.origin.x / 1e308 - line.origin.y / 1e308).abs() < 1e-14);
    // 先缩放坐标再检查方程，oracle自身不能通过相加大坐标溢出。
    let residual =
        0.6 * (line.origin.x / 1e308 + line.origin.y / 1e308 + line.origin.z / 1e308) - 1.6;
    assert!(residual.abs() < 1e-14, "normalized residual={residual}");
}

#[test]
fn coefficient_normalization_keeps_equal_subnormal_scales() {
    let scale = f64::from_bits(1);
    let result = plane_plane_equations_checked(
        (XYZ::new(scale, scale, scale), scale),
        (XYZ::new(1.0, -1.0, 0.0), 0.0),
        0.0,
        0.0,
    )
    .unwrap();
    let PlanePlaneRelation::Line(line) = result else {
        panic!("同尺度消去应保有限支撑");
    };
    assert!((line.origin.x + line.origin.y + line.origin.z - 1.0).abs() < 1e-14);
    assert!((line.origin.x - line.origin.y).abs() < 1e-14);
}

#[test]
fn normal_component_underflow_is_an_explicit_range_error_not_coincidence() {
    for sign in [-1.0_f32, 1.0] {
        let normal = XYZ::new(1e30_f32, sign * 1e-30, 0.0);
        // 原方程联立x=0后仍要求y=0，交集为Z轴，不能丢掉第二分量后说共面。
        assert_eq!(
            plane_plane_equations_checked((normal, 0.0), (XYZ::X, 0.0), 0.0, 0.0),
            Err(PlanePlaneError::NonFiniteResult)
        );
        assert_eq!(
            plane_plane_checked(
                &Plane {
                    origin: XYZ::ZERO,
                    normal
                },
                &Plane::yz(),
                0.0,
                0.0
            ),
            Err(PlanePlaneError::NonFiniteResult)
        );
    }
    for sign in [-1.0_f64, 1.0] {
        assert_eq!(
            plane_plane_equations_checked(
                (XYZ::new(1e308_f64, sign * 1e-308, 0.0), 0.0),
                (XYZ::X, 0.0),
                0.0,
                0.0
            ),
            Err(PlanePlaneError::NonFiniteResult)
        );
    }
}

#[test]
fn representable_small_normal_components_still_produce_the_intersection_line() {
    for scale in [1e-20_f32, 1.0, 1e20] {
        let normal = XYZ::new(scale, scale * 1e-10, 0.0);
        let PlanePlaneRelation::Line(line) =
            plane_plane_equations_checked((normal, 0.0), (XYZ::X, 0.0), 0.0, 0.0).unwrap()
        else {
            panic!("仍可表示的非零夹角必须保留真实交线");
        };
        assert_eq!(line.origin, XYZ::ZERO);
        assert_eq!(line.direction.x, 0.0);
        assert_eq!(line.direction.y, 0.0);
        assert_eq!(line.direction.z.abs(), 1.0);
    }
}

#[test]
fn nonzero_implicit_offset_cannot_underflow_into_coincidence() {
    assert_eq!(
        plane_plane_equations_checked(
            (XYZ::new(1e30_f32, 0.0, 0.0), 1e-30),
            (XYZ::X, 0.0),
            0.0,
            0.0
        ),
        Err(PlanePlaneError::NonFiniteResult)
    );
    assert_eq!(
        plane_plane_equations_checked(
            (XYZ::new(1e308_f64, 0.0, 0.0), 1e-308),
            (XYZ::X, 0.0),
            0.0,
            0.0
        ),
        Err(PlanePlaneError::NonFiniteResult)
    );
}
