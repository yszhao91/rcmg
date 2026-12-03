//! 原结构族的职责分组；成熟度与叶级目录合同保持原记录。
use super::*;

pub(super) const NUMERIC_CERTIFIED_REPRESENTATION: F = f!(
    "numeric.certified_representation",
    "认证数值表示",
    D::CertifiedNumeric,
    "rcmg-scalar",
    A::Workspace,
    U::ImmutableBuild,
    M::Partial,
    SCALAR_CATALOG,
    Registered,
    &[
        C::CertifiedPredicate,
        C::ExactConstruction,
        C::ErrorBoundPropagation,
    ],
    &[
        "Interval",
        "Floating Expansion",
        "Rational",
        "Algebraic Number",
        "Lazy Exact",
    ],
    "稳健谓词、精确求交、布尔分类、误差证明",
);

pub(super) const NUMERIC_SPARSE_MATRIX: F = f!(
    "numeric.sparse_matrix",
    "稀疏矩阵存储",
    D::SparseNumeric,
    "rcmg-linalg",
    A::Workspace,
    U::Transactional,
    M::Partial,
    LINALG_CATALOG,
    Registered,
    &[C::SparseLinearOperator, C::BlockPartition],
    &[
        "COO",
        "CSR",
        "CSC",
        "BSR",
        "Skyline",
        "Profile Matrix",
        "Symmetric Packed",
    ],
    "草图求解、装配闭环、机构动力学",
);

pub(super) const NUMERIC_SYMBOLIC_FACTORIZATION: F = f!(
    "numeric.symbolic_factorization",
    "符号分解结构",
    D::SparseNumeric,
    "rcmg-linalg",
    A::Workspace,
    U::Versioned,
    M::Partial,
    LINALG_CATALOG,
    Registered,
    &[C::SymbolicFactorization, C::DependencyOrdering],
    &[
        "Elimination Tree",
        "Supernodal Tree",
        "Fill Graph",
        "Permutation Map",
    ],
    "重复求解、稀疏消元、填充控制",
);

pub(super) const NUMERIC_BLOCK_SYSTEM: F = f!(
    "numeric.block_system",
    "块方程结构",
    D::SparseNumeric,
    "rcmg-linalg",
    A::Workspace,
    U::Transactional,
    M::Partial,
    LINALG_CATALOG,
    Registered,
    &[
        C::SparseLinearOperator,
        C::BlockPartition,
        C::SymbolicFactorization,
    ],
    &[
        "Block CSR",
        "Schur Layout",
        "KKT Layout",
        "Frontal Matrix",
        "Assembly Matrix",
    ],
    "多体约束、KKT 系统、Schur 补求解",
);
