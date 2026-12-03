//! RCMG 结构能力全景模型。
//!
//! 本模块描述“需要什么能力”，不承载具体算法实现，也不绑定 CAD 场景。

/// 结构家族所属的逻辑模块。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureDomain {
    SpatialAcceleration,
    MetricSearch,
    RangeQuery,
    PlanarGeometry,
    Topology,
    VolumetricRepresentation,
    GraphAndConnectivity,
    NumericalStructure,
    TemporalAndKinetic,
    StorageAndVersioning,
    ParallelAndGpu,
    ProbabilisticAndAttribute,
}

/// 结构家族必须公开的语义能力，而不是具体算法名称。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureCapability {
    RayCast,
    SegmentCast,
    Nearest,
    KNearest,
    RadiusQuery,
    WindowQuery,
    PointLocation,
    OverlapQuery,
    OverlapPairGeneration,
    FrustumQuery,
    PlaneQuery,
    OrderedTraversal,
    ExactMetricQuery,
    ApproximateMetricQuery,
    HighDimensionalQuery,
    IntervalStabbing,
    RangeAggregate,
    FaceEdgeVertexIncidence,
    NonManifoldIncidence,
    BoundaryTraversal,
    EulerEditing,
    ConnectedComponents,
    DynamicConnectivity,
    ShortestPath,
    DependencyTraversal,
    ConstraintPropagation,
    SparseAssembly,
    SparseFactorization,
    IncrementalLinearization,
    VoxelAccess,
    SignedDistance,
    IsoSurfaceExtraction,
    BooleanHierarchy,
    TransformHierarchy,
    TemporalCoherence,
    ContinuousCollisionCandidates,
    Snapshot,
    TransactionalUpdate,
    OutOfCorePaging,
    CompressedStorage,
    GpuBuild,
    GpuTraversal,
    MembershipFilter,
    AttributeFiltering,
}

/// 数据变化方式，用于阻止静态结构被误用于高频编辑场景。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UpdateModel {
    ImmutableBuild,
    Refit,
    Incremental,
    FullyDynamic,
    PersistentCopyOnWrite,
    Streaming,
}

/// 数据驻留方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResidencyModel {
    CpuMemory,
    CacheAwareCpu,
    GpuMemory,
    OutOfCore,
    Distributed,
}

/// 专业 CAD 路线中的交付优先级。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DeliveryTier {
    Foundation,
    Professional,
    Advanced,
}

/// 一个可替换结构家族的治理规格。
#[derive(Debug, Clone, Copy)]
pub struct StructureFamilySpec {
    pub key: &'static str,
    pub display_name: &'static str,
    pub domain: StructureDomain,
    pub tier: DeliveryTier,
    pub representative_algorithms: &'static [&'static str],
    pub capabilities: &'static [StructureCapability],
    pub update_models: &'static [UpdateModel],
    pub residency_models: &'static [ResidencyModel],
}

impl StructureFamilySpec {
    /// 判断家族是否覆盖指定语义能力。
    pub fn supports(&self, capability: StructureCapability) -> bool {
        self.capabilities.contains(&capability)
    }
}

/// 场景只声明能力需求，禁止直接指定某个算法实现。
#[derive(Debug, Clone, Copy)]
pub struct StructureUseCase {
    pub key: &'static str,
    pub required: &'static [StructureCapability],
    pub optional: &'static [StructureCapability],
    pub accepted_updates: &'static [UpdateModel],
    pub accepted_residencies: &'static [ResidencyModel],
}
