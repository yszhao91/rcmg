/// 基础结构职责所属的问题域。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StructureRoleDomain {
    /// 认证标量、稀疏数值与数值分解。
    Numeric,
    /// 空间查询、邻近和时空索引。
    Spatial,
    /// 精确拓扑和集合分类。
    Topology,
    /// 网格邻接和多分辨率表示。
    Mesh,
    /// 通用图、遍历与动态连通。
    Graph,
    /// 约束关联、分解和求解装配。
    Constraint,
    /// 参数域、装配实例和 CAD 语义。
    Cad,
    /// 外存、版本和持久化。
    Storage,
    /// 流式序列和并行运行时。
    Runtime,
}

impl StructureRoleDomain {
    /// 所有必须在职责目录中出现的问题域。
    pub const ALL: [Self; 9] = [
        Self::Numeric,
        Self::Spatial,
        Self::Topology,
        Self::Mesh,
        Self::Graph,
        Self::Constraint,
        Self::Cad,
        Self::Storage,
        Self::Runtime,
    ];
}

/// 专业能力交付层级。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StructureRoleTier {
    /// 任何可靠几何内核都必须具备。
    Foundation,
    /// 专业 CAD、网格和约束建模必须具备。
    Professional,
    /// 大模型、协同和生产环境必须具备。
    Scale,
}

/// 选择结构时需要考虑的性质。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StructureProperty {
    /// 结果具备可证明或认证边界。
    Certified,
    /// 结果不漏掉真实候选或范围。
    Conservative,
    /// 支持高频插入、删除或移动。
    Dynamic,
    /// 更新后保留可共享的历史版本。
    Persistent,
    /// 支持超出内存容量的数据集。
    OutOfCore,
    /// 支持确定边界下的并行处理。
    Parallel,
    /// 相同输入产生稳定一致的结果。
    Deterministic,
    /// 更新和转换保持拓扑语义。
    TopologyPreserving,
    /// 重算和版本迁移后保留对象身份。
    StableIdentity,
    /// 适用于超过三维的参数或特征空间。
    HighDimensional,
    /// 数据布局面向缓存和批处理。
    CacheLocal,
    /// 能利用连续帧或增量变化的相干性。
    TemporalCoherent,
}

/// 与具体算法解耦的基础结构职责。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StructureRole {
    /// 提供区间、展开式或精确谓词等认证标量。
    CertifiedScalar,
    /// 将局部方程装配为全局稀疏系统。
    SparseAssembly,
    /// 分解或求解稀疏线性系统。
    SparseFactorization,
    /// 为稀疏分解选择稳定消元顺序。
    EliminationOrdering,
    /// 为静态几何生成保守碰撞候选。
    StaticBroadPhase,
    /// 为运动几何增量维护碰撞候选。
    DynamicBroadPhase,
    /// 按指定度量执行最近邻查询。
    NearestNeighbour,
    /// 执行轴对齐范围与窗口查询。
    OrthogonalRange,
    /// 执行一维区间重叠和根隔离查询。
    IntervalQuery,
    /// 定位点所属单元、区域或拓扑位置。
    PointLocation,
    /// 按误差或占用自适应细分空间。
    SpatialSubdivision,
    /// 保存和查询稀疏体素或隐式体场。
    VolumetricField,
    /// 索引随时间变化的空间包围关系。
    TemporalSpatialIndex,
    /// 表达流形曲面和网格邻接。
    SurfaceAdjacency,
    /// 表达修复过程中的非流形邻接。
    NonManifoldAdjacency,
    /// 表达精确实体边界和拓扑关系。
    ExactSolidTopology,
    /// 表达并组合布尔集合语义。
    BooleanSet,
    /// 提供多分辨率或渐进网格表示。
    ProgressiveMesh,
    /// 支持依赖图和拓扑图遍历。
    GraphTraversal,
    /// 在增量更新下维护连接分量。
    DynamicConnectivity,
    /// 表达变量、实体和约束的关联关系。
    ConstraintIncidence,
    /// 将约束系统拆分为可独立求解的子系统。
    ConstraintDecomposition,
    /// 索引曲线和曲面的参数空间。
    ParameterSpaceIndex,
    /// 表达零件定义和装配实例层级。
    AssemblyOccurrence,
    /// 为模型对象提供跨重算稳定身份。
    StableObjectIdentity,
    /// 提供可回滚、可共享的版本快照。
    VersionedSnapshot,
    /// 索引和流式访问外存数据。
    OutOfCoreIndex,
    /// 保存可重放的命令或事件序列。
    StreamingSequence,
    /// 调度可并行的独立算法工作项。
    ParallelWorkQueue,
}

/// 一个职责的场景和候选结构说明。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureRoleDescriptor {
    /// 与具体算法解耦的稳定职责。
    pub role: StructureRole,
    /// 职责所属的问题域。
    pub domain: StructureRoleDomain,
    /// 专业能力所需的交付层级。
    pub tier: StructureRoleTier,
    /// 仅用于架构选型，不代表已实现或可用。
    pub representative_structures: &'static [&'static str],
    /// 候选结构必须满足的性质。
    pub required_properties: &'static [StructureProperty],
    /// 职责服务的专业工作负载。
    pub use_cases: &'static [&'static str],
    /// 根据规模、更新和精度选择结构的规则。
    pub selection_rule: &'static str,
}
