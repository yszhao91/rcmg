//! 细粒度能力所有权登记。

use super::boundary::crate_boundary;

/// RCMG 中只能存在一个实现 owner 的能力族。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    /// 标量函数与容差策略。
    ScalarArithmetic,
    /// 区间、展开式与认证数值原语。
    CertifiedNumerics,
    /// 多项式与实根隔离。
    PolynomialRoots,
    /// SIMD 原语。
    Simd,
    /// 公共数学 trait。
    MathematicalTraits,
    /// 向量、矩阵、四元数等稳定值类型。
    CoreValueTypes,
    /// 稳定句柄、代际索引、版本键与持久身份映射。
    StableIdentityStorage,
    /// 持久映射、写时复制页、快照和版本 DAG。
    PersistentVersionStructures,
    /// revision 依赖图、派生缓存登记与精确失效传播。
    RevisionDependencyCache,
    /// 通用图、并查集、动态连通性与压缩邻接结构。
    GenericGraphStructures,
    /// 稠密矩阵分解与秩诊断。
    DenseFactorization,
    /// 稠密直接线性求解。
    DenseLinearSolve,
    /// CSR、CSC、BSR 等稀疏矩阵存储与装配。
    SparseMatrixStorage,
    /// 消元树、重排序、填充预测与符号分析。
    SparseSymbolicAnalysis,
    /// 稀疏 QR、Cholesky、LDLT 等数值分解。
    SparseFactorization,
    /// Krylov 与预条件迭代线性求解。
    IterativeLinearSolve,
    /// 自动微分与稀疏雅可比装配。
    AutomaticDifferentiation,
    /// 数值微分。
    NumericalDifferentiation,
    /// 数值积分。
    NumericalIntegration,
    /// 常微分方程与微分代数方程。
    DifferentialEquations,
    /// 概率统计。
    Statistics,
    /// 张量存储与计算。
    Tensor,
    /// 基础几何图元与度量。
    GeometryPrimitives,
    /// 鲁棒几何谓词。
    GeometricPredicates,
    /// 参数曲线。
    Curves,
    /// 参数曲面。
    Surfaces,
    /// 离散网格数据结构。
    MeshStructures,
    /// 保持边界的二维与三维三角剖分。
    MeshTriangulation,
    /// 网格细分、简化和平滑。
    MeshProcessing,
    /// 多分辨率网格、渐进网格、meshlet 与误差层次。
    MultiResolutionGeometry,
    /// B-Rep 数据结构与拓扑合同。
    BRepTopology,
    /// 半边、DCEL、平面排列、环与区域拓扑。
    PlanarArrangementTopology,
    /// 拓扑检查、修复和重建。
    TopologyAlgorithms,
    /// 容差桶、几何签名和缝合修复使用的规范化索引。
    GeometryCanonicalizationIndex,
    /// CSG DAG、Nef 集合、cell complex 等闭合集合表示。
    BooleanSetRepresentation,
    /// 稀疏体素、层次距离场和自适应隐式体表示。
    ImplicitVolumetricField,
    /// AABB、OBB、k-DOP 等包围体层次。
    SpatialBoundsHierarchy,
    /// KD、Ball、VP 等点集近邻索引。
    SpatialPointNeighborhood,
    /// R/R*-Tree、Quadtree、Octree 等正交范围索引。
    SpatialOrthogonalRange,
    /// BSP 与空间分类分割结构。
    SpatialPartition,
    /// Dynamic AABB Tree、Uniform Grid、SAP 等动态宽相结构。
    SpatialDynamicBroadPhase,
    /// 曲线、曲面参数域区间与细分加速结构。
    ParametricDomainAcceleration,
    /// 平面排列、曲面参数域和实体内外的点定位结构。
    SpatialPointLocation,
    /// Morton/Hilbert 编码、线性层次和空间排序。
    SpatialOrdering,
    /// 扫掠包围体、时间区间树和四维时空加速结构。
    SpatiotemporalAcceleration,
    /// 超大模型的分页、分块和层次细节索引。
    OutOfCoreHierarchy,
    /// 通用几何构造算法。
    GeometryAlgorithms,
    /// Delaunay、Voronoi、中轴与邻近剖分结构。
    ProximitySubdivision,
    /// 通用非线性无约束优化。
    NonlinearOptimization,
    /// Newton、Gauss-Newton、LM 与 Dog-Leg 最小二乘。
    LeastSquaresOptimization,
    /// SQP、增广拉格朗日与一般约束优化。
    ConstrainedOptimization,
    /// 碰撞检测与距离查询。
    Collision,
    /// 通用约束语义、约束图与雅可比合同。
    ConstraintModeling,
    /// 约束图连通分量、SCC、DM 分解与块结构分析。
    ConstraintGraphDecomposition,
    /// 关节图、闭环图、运动学树和约束岛结构。
    KinematicGraphStructures,
    /// LCP、NCP、接触和摩擦互补问题。
    ComplementarityProblems,
    /// 基于真实可行性判定的子集最小冲突隔离。
    ConstraintConflictIsolation,
    /// 预算受控的精确最小基数冲突搜索。
    MinimumCardinalityConflictIsolation,
    /// 多冲突集合的最小代价修复规划。
    ConstraintConflictRepairPlanning,
    /// 游戏领域适配。
    GameDomain,
    /// 物理领域适配。
    PhysicsDomain,
    /// CAD 精确 B-Rep 与布尔建模语义。
    CadExactModeling,
    /// 参数化特征、历史树和持久命名。
    CadFeatureModeling,
    /// STEP、IGES 等精确交换协议。
    CadExchange,
    /// 装配、配合、机构和运动学语义。
    CadAssembly,
    /// 装配 occurrence DAG、实例表、位姿层次与配置图。
    AssemblyOccurrenceGraph,
    /// 板金、焊件、公差和制造语义。
    CadManufacturing,
    /// AI 领域适配。
    AiDomain,
    /// 机器人领域适配。
    RobotDomain,
    /// BIM 领域适配。
    BimDomain,
    /// 自动驾驶领域适配。
    AutonomousDomain,
    /// GPU 计算后端。
    GpuBackend,
    /// 外部语言 ABI。
    ForeignFunctionInterface,
}

/// 能力的唯一 owner 与规范访问路径。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapabilityBoundary {
    /// 能力标识。
    pub capability: Capability,
    /// 唯一实现 owner。
    pub owner: &'static str,
    /// 根 crate 下的规范访问路径。
    pub canonical_path: &'static str,
}

/// 全部能力的唯一所有权登记。
pub const CAPABILITY_BOUNDARIES: &[CapabilityBoundary] = &[
    owns(
        Capability::ScalarArithmetic,
        "rcmg-scalar",
        "numerics::scalar",
    ),
    owns(
        Capability::CertifiedNumerics,
        "rcmg-scalar",
        "numerics::scalar",
    ),
    owns(
        Capability::PolynomialRoots,
        "rcmg-scalar",
        "numerics::scalar",
    ),
    owns(Capability::Simd, "rcmg-simd", "platform::simd"),
    owns(Capability::MathematicalTraits, "rcmg-traits", "core"),
    owns(Capability::CoreValueTypes, "rcmg-core", "core"),
    owns(
        Capability::StableIdentityStorage,
        "rcmg-core",
        "core::identity",
    ),
    owns(
        Capability::PersistentVersionStructures,
        "rcmg-core",
        "core::persistent",
    ),
    owns(
        Capability::RevisionDependencyCache,
        "rcmg-core",
        "core::revision_cache",
    ),
    owns(
        Capability::GenericGraphStructures,
        "rcmg-core",
        "core::graph",
    ),
    owns(
        Capability::DenseFactorization,
        "rcmg-linalg",
        "numerics::linalg",
    ),
    owns(
        Capability::DenseLinearSolve,
        "rcmg-linalg",
        "numerics::linalg",
    ),
    owns(
        Capability::SparseMatrixStorage,
        "rcmg-linalg",
        "numerics::linalg::sparse",
    ),
    owns(
        Capability::SparseSymbolicAnalysis,
        "rcmg-linalg",
        "numerics::linalg::sparse",
    ),
    owns(
        Capability::SparseFactorization,
        "rcmg-linalg",
        "numerics::linalg::sparse",
    ),
    owns(
        Capability::IterativeLinearSolve,
        "rcmg-linalg",
        "numerics::linalg::iterative",
    ),
    owns(
        Capability::AutomaticDifferentiation,
        "rcmg-calculus",
        "numerics::calculus",
    ),
    owns(
        Capability::NumericalDifferentiation,
        "rcmg-calculus",
        "numerics::calculus",
    ),
    owns(
        Capability::NumericalIntegration,
        "rcmg-calculus",
        "numerics::calculus",
    ),
    owns(
        Capability::DifferentialEquations,
        "rcmg-calculus",
        "numerics::calculus",
    ),
    owns(Capability::Statistics, "rcmg-stats", "numerics::stats"),
    owns(Capability::Tensor, "rcmg-tensor", "numerics::tensor"),
    owns(
        Capability::GeometryPrimitives,
        "rcmg-geometry",
        "geometry::primitives",
    ),
    owns(
        Capability::GeometricPredicates,
        "rcmg-geometry",
        "geometry::primitives::predicates",
    ),
    owns(Capability::Curves, "rcmg-curve", "geometry::curve"),
    owns(Capability::Surfaces, "rcmg-surface", "geometry::surface"),
    owns(Capability::MeshStructures, "rcmg-mesh", "geometry::mesh"),
    owns(
        Capability::MeshTriangulation,
        "rcmg-mesh",
        "geometry::mesh::triangulation",
    ),
    owns(Capability::MeshProcessing, "rcmg-mesh", "geometry::mesh"),
    owns(
        Capability::MultiResolutionGeometry,
        "rcmg-mesh",
        "geometry::mesh::hierarchy",
    ),
    owns(Capability::BRepTopology, "rcmg-topo", "geometry::topology"),
    owns(
        Capability::PlanarArrangementTopology,
        "rcmg-topo",
        "geometry::topology::planar_arrangement",
    ),
    owns(
        Capability::TopologyAlgorithms,
        "rcmg-topo",
        "geometry::topology",
    ),
    owns(
        Capability::GeometryCanonicalizationIndex,
        "rcmg-topo",
        "geometry::topology::canonicalization",
    ),
    owns(
        Capability::BooleanSetRepresentation,
        "rcmg-topo",
        "geometry::topology::boolean_set",
    ),
    owns(
        Capability::ImplicitVolumetricField,
        "rcmg-geometry",
        "geometry::primitives::field",
    ),
    owns(
        Capability::SpatialBoundsHierarchy,
        "rcmg-spatial",
        "algorithmic::spatial::bounds",
    ),
    owns(
        Capability::SpatialPointNeighborhood,
        "rcmg-spatial",
        "algorithmic::spatial::point",
    ),
    owns(
        Capability::SpatialOrthogonalRange,
        "rcmg-spatial",
        "algorithmic::spatial::range",
    ),
    owns(
        Capability::SpatialPartition,
        "rcmg-spatial",
        "algorithmic::spatial::partition",
    ),
    owns(
        Capability::SpatialDynamicBroadPhase,
        "rcmg-spatial",
        "algorithmic::spatial::dynamic",
    ),
    owns(
        Capability::ParametricDomainAcceleration,
        "rcmg-spatial",
        "algorithmic::spatial::parametric",
    ),
    owns(
        Capability::SpatialPointLocation,
        "rcmg-spatial",
        "algorithmic::spatial::point_location",
    ),
    owns(
        Capability::SpatialOrdering,
        "rcmg-spatial",
        "algorithmic::spatial::ordering",
    ),
    owns(
        Capability::SpatiotemporalAcceleration,
        "rcmg-spatial",
        "algorithmic::spatial::temporal",
    ),
    owns(
        Capability::OutOfCoreHierarchy,
        "rcmg-spatial",
        "algorithmic::spatial::out_of_core",
    ),
    owns(
        Capability::GeometryAlgorithms,
        "rcmg-algo",
        "algorithmic::generic",
    ),
    owns(
        Capability::ProximitySubdivision,
        "rcmg-algo",
        "algorithmic::proximity",
    ),
    owns(
        Capability::NonlinearOptimization,
        "rcmg-optim",
        "numerics::optimization",
    ),
    owns(
        Capability::LeastSquaresOptimization,
        "rcmg-optim",
        "numerics::optimization",
    ),
    owns(
        Capability::ConstrainedOptimization,
        "rcmg-optim",
        "numerics::optimization",
    ),
    owns(
        Capability::Collision,
        "rcmg-collision",
        "algorithmic::collision",
    ),
    owns(
        Capability::ConstraintModeling,
        "rcmg-constraints",
        "algorithmic::constraints",
    ),
    owns(
        Capability::ConstraintGraphDecomposition,
        "rcmg-constraints",
        "algorithmic::constraints::graph",
    ),
    owns(
        Capability::KinematicGraphStructures,
        "rcmg-constraints",
        "algorithmic::constraints::kinematics",
    ),
    owns(
        Capability::ComplementarityProblems,
        "rcmg-constraints",
        "algorithmic::constraints",
    ),
    owns(
        Capability::ConstraintConflictIsolation,
        "rcmg-constraints",
        "algorithmic::constraints",
    ),
    owns(
        Capability::MinimumCardinalityConflictIsolation,
        "rcmg-constraints",
        "algorithmic::constraints",
    ),
    owns(
        Capability::ConstraintConflictRepairPlanning,
        "rcmg-constraints",
        "algorithmic::constraints",
    ),
    owns(Capability::GameDomain, "rcmg-game", "domain::game"),
    owns(Capability::PhysicsDomain, "rcmg-physics", "domain::physics"),
    owns(
        Capability::CadExactModeling,
        "rcmg-cad",
        "domain::cad::exact",
    ),
    owns(Capability::CadFeatureModeling, "rcmg-cad", "domain::cad"),
    owns(Capability::CadExchange, "rcmg-cad", "domain::cad::exchange"),
    owns(Capability::CadAssembly, "rcmg-cad", "domain::cad::assembly"),
    owns(
        Capability::AssemblyOccurrenceGraph,
        "rcmg-cad",
        "domain::cad::assembly::occurrence",
    ),
    owns(Capability::CadManufacturing, "rcmg-cad", "domain::cad"),
    owns(Capability::AiDomain, "rcmg-ai", "domain::ai"),
    owns(Capability::RobotDomain, "rcmg-robot", "domain::robot"),
    owns(Capability::BimDomain, "rcmg-bim", "domain::bim"),
    owns(
        Capability::AutonomousDomain,
        "rcmg-autonomous",
        "domain::autonomous",
    ),
    owns(Capability::GpuBackend, "rcmg-gpu", "platform::gpu"),
    owns(
        Capability::ForeignFunctionInterface,
        "rcmg-ffi",
        "platform::ffi",
    ),
];

const fn owns(
    capability: Capability,
    owner: &'static str,
    canonical_path: &'static str,
) -> CapabilityBoundary {
    CapabilityBoundary {
        capability,
        owner,
        canonical_path,
    }
}

/// 能力登记自身的结构错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchitectureRegistryError {
    /// 同一能力被登记了多次。
    DuplicateCapability(Capability),
    /// 能力引用了未登记的 owner crate。
    UnknownOwner(Capability, &'static str),
    /// 某个 crate 没有任何细粒度能力登记。
    OwnerWithoutCapability(&'static str),
}

/// 查询能力登记。
pub fn capability_boundary(capability: Capability) -> Option<&'static CapabilityBoundary> {
    CAPABILITY_BOUNDARIES
        .iter()
        .find(|entry| entry.capability == capability)
}

/// 查询能力的唯一实现 owner。
pub fn capability_owner(capability: Capability) -> Option<&'static str> {
    capability_boundary(capability).map(|entry| entry.owner)
}

/// 枚举一个 crate 唯一拥有的全部细粒度能力。
pub fn capabilities_owned_by(
    owner: &str,
) -> impl Iterator<Item = &'static CapabilityBoundary> + '_ {
    CAPABILITY_BOUNDARIES
        .iter()
        .filter(move |entry| entry.owner == owner)
}

/// 校验 crate 边界与能力所有权登记是否完整且无重复。
pub fn validate_architecture_registry() -> Result<(), ArchitectureRegistryError> {
    for (index, entry) in CAPABILITY_BOUNDARIES.iter().enumerate() {
        if crate_boundary(entry.owner).is_none() {
            return Err(ArchitectureRegistryError::UnknownOwner(
                entry.capability,
                entry.owner,
            ));
        }
        if CAPABILITY_BOUNDARIES[index + 1..]
            .iter()
            .any(|other| other.capability == entry.capability)
        {
            return Err(ArchitectureRegistryError::DuplicateCapability(
                entry.capability,
            ));
        }
    }
    for owner in super::boundary::CRATE_BOUNDARIES {
        if !CAPABILITY_BOUNDARIES
            .iter()
            .any(|entry| entry.owner == owner.package)
        {
            return Err(ArchitectureRegistryError::OwnerWithoutCapability(
                owner.package,
            ));
        }
    }
    Ok(())
}
