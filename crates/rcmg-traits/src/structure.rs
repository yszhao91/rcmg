//! 跨 crate 的数据结构后端登记契约。
//!
//! 本模块位于 Foundation 层，只定义无领域依赖的稳定类型，使标量、核心、数学、
//! 几何和算法 owner 都能提交同一种叶级目录。

/// 调用方可依赖的细粒度结构能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureCapability {
    /// 带证明或过滤回退的稳健谓词。
    CertifiedPredicate,
    /// 可保持精确性的构造结果。
    ExactConstruction,
    /// 误差界和区间传播。
    ErrorBoundPropagation,
    /// 包围体或正交范围查询。
    BoundsRange,
    /// 射线查询。
    RayCast,
    /// 最近邻查询。
    Nearest,
    /// K 近邻查询。
    KNearest,
    /// 候选对宽相查询。
    PairBroadPhase,
    /// 点定位或内外分类。
    PointLocation,
    /// 区间刺点或重叠查询。
    IntervalStabbing,
    /// 增量插入。
    IncrementalInsert,
    /// 增量删除。
    IncrementalRemove,
    /// 原地重拟合。
    Refit,
    /// 曲线曲面参数域查询。
    ParameterLookup,
    /// 拓扑关联查询。
    TopologyIncidence,
    /// 动态连通分析。
    DynamicConnectivity,
    /// 依赖顺序分析。
    DependencyOrdering,
    /// revision 依赖登记和精确失效传播。
    RevisionInvalidation,
    /// 稀疏线性算子。
    SparseLinearOperator,
    /// 稀疏符号分解。
    SymbolicFactorization,
    /// 块结构划分。
    BlockPartition,
    /// 时间窗口查询。
    TimeWindow,
    /// 机构位姿、速度或传动关系传播。
    KinematicPropagation,
    /// 空间排序或空间填充曲线编码。
    SpatialOrdering,
    /// 外存、分页或流式访问。
    OutOfCoreAccess,
    /// 稳定身份。
    StableIdentity,
    /// 版本化访问。
    VersionedAccess,
}

/// 结构后端支持的更新模型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureUpdateModel {
    /// 构建后不可变。
    ImmutableBuild,
    /// 保持拓扑并重拟合包围数据。
    Refit,
    /// 支持增量插删改。
    Incremental,
    /// 由运动事件驱动更新。
    Kinetic,
    /// 保留版本或快照。
    Versioned,
    /// 在事务边界内修改。
    Transactional,
}

/// 单个实际算法后端的交付成熟度。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeafBackendMaturity {
    /// 已有稳定可调用实现。
    Available,
    /// 已有实现但能力或工程质量尚未完整。
    Experimental,
    /// 仅完成架构登记。
    Planned,
}

/// 后端支持的维度范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureDimensionality {
    /// 一维。
    One,
    /// 二维。
    Two,
    /// 三维。
    Three,
    /// 任意正维度或不以欧氏维度描述。
    Arbitrary,
}

/// 一个 owner crate 的目录身份。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeafStructureCatalog {
    /// 跨版本稳定目录 ID。
    pub id: &'static str,
    /// 唯一所有权 crate。
    pub owner_crate: &'static str,
    /// 叶级目录的公开 Rust 路径。
    pub rust_path: &'static str,
}

/// 实际结构描述符对全局治理层提供的最小只读接口。
pub trait LeafStructureBackend {
    /// 稳定后端 ID。
    fn id(&self) -> &'static str;
    /// 根结构目录中的稳定族 ID。
    fn family_id(&self) -> &'static str;
    /// 用户可读名称。
    fn display_name(&self) -> &'static str;
    /// 交付成熟度。
    fn maturity(&self) -> LeafBackendMaturity;
    /// 已实现后端的公开 Rust 类型或模块。
    fn implementation_type(&self) -> Option<&'static str>;
    /// 主要更新模型。
    fn update_model(&self) -> StructureUpdateModel;
    /// 原生维度范围。
    fn dimensionality(&self) -> StructureDimensionality;
    /// 可枚举通用能力的数量。
    fn capability_count(&self) -> usize;
    /// 将领域能力映射为第 `index` 个通用能力。
    fn capability(&self, index: usize) -> Option<StructureCapability>;
    /// 非空的稳定负载描述或标签。
    fn workload_tags(&self) -> &'static str;
}
