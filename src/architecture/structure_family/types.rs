//! 基础结构族目录的稳定类型。

/// 基础结构所属的正交能力域。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureDomain {
    /// 认证标量、区间和精确谓词。
    CertifiedNumeric,
    /// 包围层次与宽相结构。
    SpatialHierarchy,
    /// 精确度量邻近查询。
    SpatialNearest,
    /// 近似邻近查询。
    SpatialApproximateNearest,
    /// 正交区域和范围查询。
    SpatialRegion,
    /// 规则网格与空间哈希。
    SpatialGrid,
    /// 区间索引与扫描结构。
    SpatialInterval,
    /// 点定位和空间分类。
    SpatialLocation,
    /// 稀疏体素与体场结构。
    SpatialVoxel,
    /// 时空和连续运动索引。
    SpatialTemporal,
    /// 曲线与曲面参数域索引。
    ParametricIndex,
    /// 自适应空间细分结构。
    ProximitySubdivision,
    /// 精确边界表示与拓扑关系。
    Topology,
    /// 布尔集合表达结构。
    BooleanSet,
    /// 隐式体和标量场结构。
    VolumetricField,
    /// 网格连接与邻接结构。
    MeshConnectivity,
    /// 多分辨率和渐进表示。
    MultiResolution,
    /// 通用图与动态连通结构。
    GraphConnectivity,
    /// 稀疏矩阵和分解结构。
    SparseNumeric,
    /// 约束关联与分解结构。
    ConstraintStructure,
    /// 产品、零件和装配实例结构。
    AssemblyStructure,
    /// 外存和持久化结构。
    PersistentStorage,
    /// 稳定身份与版本快照结构。
    VersionedIdentity,
}

pub use rcmg_core::{StructureCapability, StructureUpdateModel};

/// 叶级机器目录的接入状态，不代表具体算法已经实现。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeafCatalogState {
    /// 所有权 crate 已提供机器可读目录。
    Registered,
    /// 已有目录但结构族或元数据尚未覆盖完整。
    Partial,
    /// 架构要求建立目录，目前仍缺失。
    Required,
}

/// 结构相对于领域模型的权威性。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureAuthority {
    /// 不可由缓存替代的文档、身份或精确拓扑状态。
    Authoritative,
    /// 可由权威状态和 revision 重建的加速数据。
    Derived,
    /// 单次算法、求解或修复事务拥有的工作结构。
    Workspace,
}

/// 结构族当前交付成熟度。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureMaturity {
    /// 具备稳定实现和生产契约。
    Available,
    /// 已有实现但能力或目录尚不完整。
    Partial,
    /// 已纳入架构但尚未交付。
    Planned,
}

/// 一个跨域基础结构族的治理描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureFamilyDescriptor {
    /// 跨版本稳定 ID，命令行和诊断必须使用它。
    pub id: &'static str,
    /// 面向用户和诊断界面的名称。
    pub display_name: &'static str,
    /// 结构族所属的正交能力域。
    pub domain: StructureDomain,
    /// 唯一实现所有权 crate。
    pub owner_crate: &'static str,
    /// 结构相对于领域模型的权威性。
    pub authority: StructureAuthority,
    /// 结构数据的更新方式。
    pub update_model: StructureUpdateModel,
    /// 族级成熟度；具体后端仍由叶级目录分别记录。
    pub maturity: StructureMaturity,
    /// 叶级机器目录的 Rust 路径；缺失时必须为 None。
    pub leaf_catalog: Option<&'static str>,
    /// 叶级机器目录当前接入状态。
    pub leaf_catalog_state: LeafCatalogState,
    /// 结构族必须提供的能力集合。
    pub capabilities: &'static [StructureCapability],
    /// 代表性后端仅用于完整性治理，不是调用方选择 API。
    pub representative_backends: &'static [&'static str],
    /// 该结构族必须服务的专业 CAD 负载。
    pub cad_workloads: &'static str,
}

impl StructureFamilyDescriptor {
    /// 判断结构族是否提供指定能力。
    pub fn supports(self, capability: StructureCapability) -> bool {
        self.capabilities.contains(&capability)
    }
}
