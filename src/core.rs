//! 稳定的基础数据类型与公共 trait 门面。

pub use rcmg_core::{
    FloatScalar, Mat2, Mat3, Mat4, Quat, RcmgError, Result, Scalar, SignedScalar, Vec2, Vec3, XY,
    XYA, XYZ, XYZA, XYZW,
};
pub use rcmg_traits::{BoundingVolume, Matrix, SquareMatrix, Topology, VectorSpace};

#[doc(inline)]
pub use rcmg_traits::{DifferentiableScalar, FloatConstants};

/// Owner的通用范数、补偿归约和在线均值；不再在门面复制实现或状态。
#[doc(inline)]
pub use rcmg_core::reduction;

/// 通用图、连通结构和离线区间调度；计算仍由唯一的rcmg-core实现。
pub mod graph {
    pub use rcmg_core::directed_graph::*;
    pub use rcmg_core::disjoint_set::*;
    pub use rcmg_core::graph::*;
    pub use rcmg_core::segment_tree_schedule::*;
}

/// 稳定身份与代际存储，不混入作者文档、UI选择或事务语义。
pub mod identity {
    pub use rcmg_core::generational_arena::*;
}

/// 内存中结构共享的不可变快照、版本DAG、分支与验证合同。
pub mod persistent {
    pub use rcmg_core::revision::{
        Revision, RevisionBranch, RevisionBranchId, RevisionDag, RevisionEdit, RevisionError,
        RevisionId, RevisionMetadata, RevisionStatistics, RevisionValidationIssue,
        RevisionValidationIssueKind, RevisionValidationReport,
    };
}

/// 按修订与依赖键管理派生结果、精确失效和预算的原缓存合同。
pub mod revision_cache {
    pub use rcmg_core::revision::cache::*;
}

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
