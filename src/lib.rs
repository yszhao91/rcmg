//! RCMG 提供可独立消费的数据结构、数学、几何、约束与工程建模计算入口。
//!
//! 根 crate 只负责稳定门面与能力装配，不承载算法实现。各能力必须先进入唯一归属的
//! 子 crate，再由对应分层门面导出。

#![warn(missing_docs)]

pub mod architecture;

#[cfg(feature = "core")]
pub mod core;
#[cfg(feature = "math")]
pub mod numerics;

/// 旧版数学入口。新代码应使用 [`numerics`]。
#[cfg(feature = "math")]
#[path = "compatibility_math.rs"]
pub mod math;

#[cfg(feature = "algorithm")]
pub mod algorithmic;
#[cfg(feature = "geometry")]
pub mod geometry;

#[cfg(any(
    feature = "domain-game",
    feature = "physics",
    feature = "cad",
    feature = "ai",
    feature = "robotics",
    feature = "bim",
    feature = "autonomous"
))]
pub mod domain;

#[cfg(any(
    feature = "ai",
    feature = "robotics",
    feature = "bim",
    feature = "autonomous"
))]
pub mod extension;

#[cfg(any(
    feature = "platform-simd",
    feature = "platform-gpu",
    feature = "platform-ffi"
))]
pub mod platform;

#[cfg(feature = "core")]
pub mod prelude;

#[cfg(all(test, feature = "full"))]
mod tests {
    use super::algorithmic::constraints::{Constraint, ConstraintType, JointType};
    use super::core::XYZ;
    use super::domain::cad::Document;
    use super::geometry::mesh::HalfEdgeMesh;
    use super::geometry::primitives::AABB;

    #[test]
    fn facade_exports_cross_domain_symbols() {
        let _point: XYZ<f32> = XYZ::new(1.0, 2.0, 3.0);
        let _bounds: AABB = AABB::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
        let _solver: Option<Constraint> = None;
        let _constraint: Option<ConstraintType> = None;
        let _joint: Option<JointType> = None;
        let _gjk: Option<crate::algorithmic::collision::GJK> = None;
        let _mesh: Option<HalfEdgeMesh> = None;
        let _doc: Option<Document> = None;
    }
}
