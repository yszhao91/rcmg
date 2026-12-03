//! 稳定的基础数据类型与公共 trait 门面。

pub use rcmg_core::{
    FloatScalar, Mat2, Mat3, Mat4, Quat, RcmgError, Result, Scalar, SignedScalar, Vec2, Vec3, XY,
    XYA, XYZ, XYZA, XYZW,
};
pub use rcmg_traits::{BoundingVolume, Matrix, SquareMatrix, Topology, VectorSpace};

/// 旧版标量扩展入口，仅用于兼容已有调用。
pub mod scalar_extensions {
    pub use rcmg_scalar::{
        ApproxEq, ExpLog,
        approx::{clamp, inverse_lerp, is_zero, is_zero_default, lerp, remap},
        root::Root,
        round::Round,
        scalar::Scalar as ScalarExt,
        sign::Sign,
        trig::Trig,
    };
}
