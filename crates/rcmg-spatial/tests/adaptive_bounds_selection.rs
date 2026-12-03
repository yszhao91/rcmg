use rcmg_core::XYZ;
use rcmg_geometry::AABB;
use rcmg_spatial::{
    AdaptiveBoundsIndex, AdaptiveBoundsOptions, SpatialOptimizationPriority, SpatialWorkloadProfile,
};

fn bounds(minimum: f32, maximum: f32) -> AABB {
    AABB::from_min_max(
        XYZ::new(minimum, minimum, minimum),
        XYZ::new(maximum, maximum, maximum),
    )
}

#[test]
fn static_ray_query_quality_selects_and_builds_bvh() {
    let profile =
        SpatialWorkloadProfile::static_bounds_ray(2, SpatialOptimizationPriority::QueryQuality);
    let plan = AdaptiveBoundsIndex::<u32>::select_plan(profile).expect("静态射线负载应有后端");
    assert_eq!(plan.backend_id, "bounds.bvh");

    let index = AdaptiveBoundsIndex::build(
        profile,
        [(10, bounds(-1.0, 1.0)), (20, bounds(3.0, 4.0))],
        AdaptiveBoundsOptions::default(),
    )
    .expect("目录选择结果必须可由同一装配根构建");
    assert_eq!(index.plan().backend_id, "bounds.bvh");
    assert_eq!(
        index
            .query_ray(XYZ::new(-2.0, -2.0, -2.0), XYZ::new(1.0, 1.0, 1.0), 12.0,)
            .expect("BVH 射线查询应成功"),
        vec![&10, &20]
    );
}

#[test]
fn static_ray_build_speed_selects_and_builds_lbvh() {
    let profile =
        SpatialWorkloadProfile::static_bounds_ray(2, SpatialOptimizationPriority::BuildSpeed);
    let plan = AdaptiveBoundsIndex::<u32>::select_plan(profile).expect("静态射线负载应有后端");
    assert_eq!(plan.backend_id, "bounds.lbvh");

    let index = AdaptiveBoundsIndex::build(
        profile,
        [(10, bounds(-1.0, 1.0)), (20, bounds(3.0, 4.0))],
        AdaptiveBoundsOptions::default(),
    )
    .expect("LBVH 工厂必须与 Adaptive 可用后端清单一致");
    assert_eq!(index.plan().backend_id, "bounds.lbvh");
}
