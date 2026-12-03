//! 常用稳定类型的统一预导入。
//!
//! Prelude 只提供高频类型，不作为绕过分层门面的全量导出入口。

pub use crate::core::scalar_extensions::*;
pub use crate::core::{
    BoundingVolume, FloatScalar, Mat2, Mat3, Mat4, Matrix, Quat, RcmgError, Result, Scalar,
    SquareMatrix, Topology, Vec2, Vec3, VectorSpace, XY, XYA, XYZ, XYZA, XYZW,
};

#[cfg(feature = "algorithm")]
pub use crate::algorithmic::collision::{GJK, SAT};
#[cfg(feature = "algorithm")]
pub use crate::algorithmic::constraints::{Constraint, ConstraintType, JointType};
#[cfg(feature = "algorithm")]
pub use crate::algorithmic::spatial::BVH;
#[cfg(feature = "cad")]
pub use crate::domain::cad::Document;
#[cfg(feature = "domain-game")]
pub use crate::domain::game::{AABB, DVec2, DVec3, DVec4, Frustum, Plane, Ray};
#[cfg(feature = "geometry")]
pub use crate::geometry::mesh::HalfEdgeMesh;
#[cfg(feature = "geometry")]
pub use crate::geometry::primitives::{Capsule, Sphere, Triangle2, Triangle3};
#[cfg(feature = "math")]
pub use crate::numerics::linalg::Jacobian6;
#[cfg(feature = "math")]
pub use crate::numerics::optimization::BFGS;
#[cfg(feature = "math")]
pub use crate::numerics::scalar::{Expansion64, Interval64, Tolerance};
