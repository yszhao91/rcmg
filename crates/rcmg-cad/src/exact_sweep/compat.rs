//! 旧参数入口统一调用具名请求。
use super::{
    CurveGeometry, ExactProfileRegion, ExactSweepRequest, ExactSweepResult, XYZ,
    sweep_exact_regions_request,
};
/// 兼容旧参数列表的精确区域扫掠函数签名。
pub type SweepExactRegionsFn = fn(
    &[ExactProfileRegion],
    XYZ<f32>,
    XYZ<f32>,
    XYZ<f32>,
    &str,
    CurveGeometry,
    (f32, f32),
    bool,
    f32,
    f32,
    f32,
) -> Result<ExactSweepResult, &'static str>;

/// 兼容旧调用形式的精确区域扫掠入口。
pub const SWEEP_EXACT_REGIONS: SweepExactRegionsFn =
    |regions,
     profile_origin,
     profile_u,
     profile_v,
     path_source,
     path,
     path_range,
     path_closed,
     twist_radians,
     end_scale,
     tolerance| {
        sweep_exact_regions_request(ExactSweepRequest {
            regions,
            profile_origin,
            profile_u,
            profile_v,
            path_source,
            path,
            path_range,
            path_closed,
            initial_rotation_radians: 0.0,
            twist_radians,
            end_scale,
            tolerance,
        })
    };
pub use SWEEP_EXACT_REGIONS as sweep_exact_regions;

/// 兼容旧参数列表并支持初始旋转的精确扫掠函数签名。
pub type SweepExactRegionsWithInitialRotationFn = fn(
    &[ExactProfileRegion],
    XYZ<f32>,
    XYZ<f32>,
    XYZ<f32>,
    &str,
    CurveGeometry,
    (f32, f32),
    bool,
    f32,
    f32,
    f32,
    f32,
) -> Result<ExactSweepResult, &'static str>;

/// 兼容旧调用形式并支持初始旋转的精确区域扫掠入口。
pub const SWEEP_EXACT_REGIONS_WITH_INITIAL_ROTATION: SweepExactRegionsWithInitialRotationFn =
    |regions,
     profile_origin,
     profile_u,
     profile_v,
     path_source,
     path,
     path_range,
     path_closed,
     initial_rotation_radians,
     twist_radians,
     end_scale,
     tolerance| {
        sweep_exact_regions_request(ExactSweepRequest {
            regions,
            profile_origin,
            profile_u,
            profile_v,
            path_source,
            path,
            path_range,
            path_closed,
            initial_rotation_radians,
            twist_radians,
            end_scale,
            tolerance,
        })
    };
pub use SWEEP_EXACT_REGIONS_WITH_INITIAL_ROTATION as sweep_exact_regions_with_initial_rotation;
