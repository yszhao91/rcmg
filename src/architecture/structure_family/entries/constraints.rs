//! 原结构族的职责分组；成熟度与叶级目录合同保持原记录。
use super::*;

pub(super) const CONSTRAINT_BIPARTITE_GRAPH: F = f!(
    "constraint.bipartite_graph",
    "变量约束二部图",
    D::ConstraintStructure,
    "rcmg-constraints",
    A::Workspace,
    U::Incremental,
    M::Partial,
    CONSTRAINT_CATALOG,
    Registered,
    &[
        C::DynamicConnectivity,
        C::DependencyOrdering,
        C::StableIdentity,
    ],
    &[
        "Variable-Constraint Graph",
        "Equation Incidence Graph",
        "DOF Ownership Graph",
    ],
    "自由度分析、约束岛、冗余与冲突定位",
);

pub(super) const CONSTRAINT_JACOBIAN_PATTERN: F = f!(
    "constraint.jacobian_pattern",
    "Jacobian 稀疏模式",
    D::ConstraintStructure,
    "rcmg-constraints",
    A::Workspace,
    U::Versioned,
    M::Partial,
    CONSTRAINT_CATALOG,
    Registered,
    &[
        C::SparseLinearOperator,
        C::SymbolicFactorization,
        C::BlockPartition,
    ],
    &[
        "Jacobian Pattern",
        "Normal Equation Pattern",
        "Automatic-Differentiation Tape Graph",
    ],
    "增量求解、自动微分、符号分解复用",
);

pub(super) const CONSTRAINT_DECOMPOSITION: F = f!(
    "constraint.decomposition",
    "约束分解结构",
    D::ConstraintStructure,
    "rcmg-constraints",
    A::Workspace,
    U::Incremental,
    M::Partial,
    CONSTRAINT_CATALOG,
    Partial,
    &[
        C::DynamicConnectivity,
        C::DependencyOrdering,
        C::BlockPartition,
    ],
    &[
        "Cluster Graph",
        "DM Decomposition",
        "Rigid Cluster Forest",
        "Solve Dependency DAG",
    ],
    "区域约束、刚性簇、子图并行求解",
);

pub(super) const CONSTRAINT_KINEMATIC_GRAPH: F = f!(
    "constraint.kinematic_graph",
    "机构与传动图",
    D::ConstraintStructure,
    "rcmg-constraints",
    A::Workspace,
    U::Kinetic,
    M::Planned,
    CONSTRAINT_CATALOG,
    Partial,
    &[
        C::DynamicConnectivity,
        C::DependencyOrdering,
        C::TimeWindow,
        C::KinematicPropagation,
        C::StableIdentity,
    ],
    &[
        "Joint Graph",
        "Loop Closure Graph",
        "Kinematic Tree",
        "Constraint Island",
        "Contact Manifold Cache",
    ],
    "装配配合、齿轮、链条、皮带、凸轮、运动仿真",
);
