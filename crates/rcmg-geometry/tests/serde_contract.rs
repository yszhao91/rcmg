//! 直接消费原公共几何类型，防止serde能力依赖其他crate偶然合并特性。
#![cfg(feature = "serde")]

use rcmg_geometry::{
    AABB, Axis, Axis2, Box2, CoordinateSystem, CoordinateSystem2, Direction2, Direction3, Plane,
    Point2, Point3, Ray, Segment2, Segment3, Triangle2, Triangle3,
};
use serde::{Serialize, de::DeserializeOwned};

// 只证明标准serde公共约束；不引入第二codec，也不冒称二进制或JSON往返。
fn require_serde<T: Serialize + DeserializeOwned>() {}

#[test]
fn original_generic_geometry_types_support_f32_serde() {
    require_serde::<Axis<f32>>();
    require_serde::<Axis2<f32>>();
    require_serde::<Box2<f32>>();
    require_serde::<CoordinateSystem<f32>>();
    require_serde::<CoordinateSystem2<f32>>();
    require_serde::<Direction2<f32>>();
    require_serde::<Direction3<f32>>();
    require_serde::<Plane<f32>>();
    require_serde::<Point2<f32>>();
    require_serde::<Point3<f32>>();
    require_serde::<Segment2<f32>>();
    require_serde::<Segment3<f32>>();
    require_serde::<Triangle2<f32>>();
    require_serde::<Triangle3<f32>>();
}

#[test]
fn original_generic_geometry_types_support_f64_serde() {
    require_serde::<Axis<f64>>();
    require_serde::<Axis2<f64>>();
    require_serde::<Box2<f64>>();
    require_serde::<CoordinateSystem<f64>>();
    require_serde::<CoordinateSystem2<f64>>();
    require_serde::<Direction2<f64>>();
    require_serde::<Direction3<f64>>();
    require_serde::<Plane<f64>>();
    require_serde::<Point2<f64>>();
    require_serde::<Point3<f64>>();
    require_serde::<Segment2<f64>>();
    require_serde::<Segment3<f64>>();
    require_serde::<Triangle2<f64>>();
    require_serde::<Triangle3<f64>>();
}

#[test]
fn original_aabb_and_ray_support_serde() {
    require_serde::<AABB>();
    require_serde::<Ray>();
}
