//! 环面射线独立解析反例；大半径 2、小半径 0.5、对称轴 Y。

use rcmg_game::{
    intersection::{ray_torus_intersection, try_ray_torus_intersection},
    Ray, Vec3,
};
use rcmg_geometry::ray_torus::{TorusIntersectionError, TorusIntersectionOptions};

fn hit(origin: Vec3, direction: Vec3) -> Option<f32> {
    ray_torus_intersection(
        &Ray::new(origin, direction),
        Vec3::ZERO,
        Vec3::Y,
        2.0,
        0.5,
        TorusIntersectionOptions::default(),
    )
    .expect("普通解析截面必须可求解")
}

#[test]
fn radial_ray_hits_tube_surface_before_major_circle() {
    // x = 3 - t，外侧表面在 x = 2.5，不能误返回主圆 x = 2。
    let parameter = hit(Vec3::new(3.0, 0.0, 0.0), -Vec3::X).expect("径向射线必须命中");
    assert!((parameter - 0.5).abs() < 1e-5, "首交参数为 {parameter}");
}

#[test]
fn axis_parallel_ray_hits_minor_circle() {
    // x = 2 固定，y = 1 - t，截面的圆为 y² = 0.5²。
    let parameter = hit(Vec3::new(2.0, 1.0, 0.0), -Vec3::Y).expect("轴向射线必须命中管壁");
    assert!((parameter - 0.5).abs() < 1e-5, "首交参数为 {parameter}");
}

#[test]
fn ray_from_tube_interior_returns_positive_exit() {
    let parameter = hit(Vec3::new(2.0, 0.0, 0.0), Vec3::X).expect("管内射线必须找到正向出口");
    assert!((parameter - 0.5).abs() < 1e-5, "出口参数为 {parameter}");
}

#[test]
fn ray_above_tube_does_not_hit_projected_major_circle() {
    // 管壁始终满足 |y| <= 0.5，整条 y = 0.75 射线均在环面之外。
    assert_eq!(hit(Vec3::new(3.0, 0.75, 0.0), -Vec3::X), None);
}

#[test]
fn ordinary_finite_query_with_unrepresentable_parameter_returns_error_without_panic() {
    // 原始f32半径r=0.30000001192092896，首根97.69999998807907。
    // 最近f32参数误差约3.04e-6，不能达到默认1e-6；这是正常范围失败而非进程异常。
    let ray = Ray::new(Vec3::new(100.0, 0.0, 0.0), -Vec3::X);
    let expected = Err(TorusIntersectionError::UnrepresentableOutput);
    assert_eq!(
        ray_torus_intersection(
            &ray,
            Vec3::ZERO,
            Vec3::Y,
            2.0,
            0.3,
            TorusIntersectionOptions::default()
        ),
        expected
    );
    assert_eq!(
        try_ray_torus_intersection(
            &ray,
            Vec3::ZERO,
            Vec3::Y,
            2.0,
            0.3,
            TorusIntersectionOptions::default()
        ),
        expected
    );
}

#[test]
fn invalid_geometry_and_budget_limit_are_not_successful_misses() {
    let ray = Ray::new(Vec3::new(3.0, 0.0, 0.0), -Vec3::X);
    assert_eq!(
        ray_torus_intersection(
            &ray,
            Vec3::ZERO,
            Vec3::ZERO,
            2.0,
            0.5,
            TorusIntersectionOptions::default()
        ),
        Err(TorusIntersectionError::InvalidTorus)
    );
    assert_eq!(
        ray_torus_intersection(
            &ray,
            Vec3::ZERO,
            Vec3::Y,
            2.0,
            0.5,
            TorusIntersectionOptions {
                max_subdivisions: 1,
                ..Default::default()
            }
        ),
        Err(TorusIntersectionError::SubdivisionLimit)
    );
}
