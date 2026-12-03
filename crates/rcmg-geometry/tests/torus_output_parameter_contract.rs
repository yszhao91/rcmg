//! 空间残差宽松也不能替代原始射线参数t的精度合同。
use rcmg_core::XYZ;
use rcmg_geometry::{
    Ray,
    ray_torus::{TorusIntersectionError, TorusIntersectionOptions, torus_line_intersections},
};

#[test]
fn large_parameter_half_integer_roots_are_not_representable_as_f32() {
    // 真根为9,999,997.5、9,999,998.5、10,000,001.5、10,000,002.5。
    // f32在此处间距为1；空间预算1不能掩盖参数预算1e-6的失败。
    let actual = torus_line_intersections(
        &Ray {
            origin: XYZ::new(10_000_000.0, 0.0, 0.0),
            direction: -XYZ::X,
        },
        XYZ::ZERO,
        XYZ::Y,
        2.0,
        0.5,
        TorusIntersectionOptions {
            parameter_tolerance: 1e-6,
            geometric_tolerance: 1.0,
            ..Default::default()
        },
    );
    assert_eq!(actual, Err(TorusIntersectionError::UnrepresentableOutput));
}

#[test]
fn nonunit_direction_cannot_satisfy_sub_float_parameter_tolerance() {
    // 真根包含±5/6；使用3X方向保留原参数t，不能借空间残差合格放行。
    let actual = torus_line_intersections(
        &Ray {
            origin: XYZ::ZERO,
            direction: XYZ::X * 3.0,
        },
        XYZ::ZERO,
        XYZ::Y,
        2.0,
        0.5,
        TorusIntersectionOptions {
            parameter_tolerance: 1e-20,
            geometric_tolerance: 1e-6,
            ..Default::default()
        },
    );
    assert_eq!(actual, Err(TorusIntersectionError::UnrepresentableOutput));
}

#[test]
fn rounded_large_translation_must_not_falsify_spatial_residual() {
    // 唯一外切根t=2^100-1。输出f32只能为2^100；虽满足参数误差2，
    // 原始几何局部交点实际为(-1,0,2.5)，管壁残差sqrt(7.25)-2.5约0.19258。
    // 若先把origin-center舍成f64的2^100，会错误回代为(0,0,2.5)并通过。
    let actual = torus_line_intersections(
        &Ray {
            origin: XYZ::new(2.0_f32.powi(100), 0.0, 2.5),
            direction: -XYZ::X,
        },
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::Y,
        2.0,
        0.5,
        TorusIntersectionOptions {
            parameter_tolerance: 2.0,
            geometric_tolerance: 1e-6,
            ..Default::default()
        },
    );
    assert_eq!(actual, Err(TorusIntersectionError::UnrepresentableOutput));
}
