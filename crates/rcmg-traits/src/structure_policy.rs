//! 跨领域数据结构的场景适配、后端登记与兼容性策略。
//!
//! 领域层不得直接选择 BVH、KD-tree 或其他具体算法。调用方先通过场景适配器生成
//! 中立需求，owner crate 再登记叶级实现，选择策略只依据能力与工程保证筛选后端。

use crate::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// 开放式结构领域 ID，新 crate 可定义自己的稳定 ID 而无需修改中心枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StructureDomainId(pub &'static str);

/// RCMG 内建的顶层结构领域。
pub mod structure_domains {
    use super::StructureDomainId;

    /// 包围层次、范围索引、空间分区与空间排序。
    pub const SPATIAL: StructureDomainId = StructureDomainId("spatial");
    /// 稳健谓词、精确构造、区间和代数数结构。
    pub const NUMERIC: StructureDomainId = StructureDomainId("numeric");
    /// 欧氏或一般度量空间中的邻近索引。
    pub const METRIC: StructureDomainId = StructureDomainId("metric");
    /// 区间、事件、轨迹与连续时间结构。
    pub const TEMPORAL: StructureDomainId = StructureDomainId("temporal");
    /// 网格、B-Rep、arrangement 与胞腔关联结构。
    pub const TOPOLOGY: StructureDomainId = StructureDomainId("topology");
    /// 依赖、连通、场景、装配与二部关联图。
    pub const GRAPH: StructureDomainId = StructureDomainId("graph");
    /// 稀疏矩阵、块结构、消元树与符号分解结构。
    pub const SPARSE_ALGEBRA: StructureDomainId = StructureDomainId("sparse_algebra");
    /// 曲线、曲面、修剪与参数域加速结构。
    pub const PARAMETRIC: StructureDomainId = StructureDomainId("parametric");
    /// 体素、SDF、分层场与自适应网格。
    pub const FIELD: StructureDomainId = StructureDomainId("field");
    /// 稳定句柄、持久映射、revision 与增量失效结构。
    pub const IDENTITY_VERSION: StructureDomainId = StructureDomainId("identity_version");
    /// 外存分页、分块、快照和并发访问结构。
    pub const STORAGE: StructureDomainId = StructureDomainId("storage");
    /// 并发队列、任务依赖、RCU 和确定性提交结构。
    pub const EXECUTION: StructureDomainId = StructureDomainId("execution");
    /// 尚未归入内建领域的扩展结构，治理层必须显式处理。
    pub const UNCLASSIFIED: StructureDomainId = StructureDomainId("unclassified");
}

/// 按稳定族 ID 前缀映射 RCMG 内建顶层领域。
///
/// 未知族返回 [`structure_domains::UNCLASSIFIED`]，禁止静默归入任意已有领域。
pub fn structure_domain_for_family_id(family_id: &str) -> StructureDomainId {
    let prefix = family_id.split('.').next().unwrap_or(family_id);
    match prefix {
        "numeric" | "scalar" | "exact" | "predicate" | "interval" => structure_domains::NUMERIC,
        "spatial" | "bounds" | "range" | "partition" | "broad_phase" | "ordering" => {
            structure_domains::SPATIAL
        }
        "metric" | "nearest" => structure_domains::METRIC,
        "time" | "temporal" | "kinetic" | "trajectory" => structure_domains::TEMPORAL,
        "topology" | "mesh" | "arrangement" | "cell" => structure_domains::TOPOLOGY,
        "graph" | "dependency" | "connectivity" => structure_domains::GRAPH,
        "sparse" | "linalg" | "matrix" | "tensor" => structure_domains::SPARSE_ALGEBRA,
        "parameter" | "parametric" | "curve_domain" | "surface_domain" => {
            structure_domains::PARAMETRIC
        }
        "field" | "voxel" | "sdf" => structure_domains::FIELD,
        "identity" | "revision" | "version" => structure_domains::IDENTITY_VERSION,
        "storage" | "out_of_core" | "paged" => structure_domains::STORAGE,
        "execution" | "concurrent" | "scheduler" | "queue" => structure_domains::EXECUTION,
        _ => structure_domains::UNCLASSIFIED,
    }
}

/// 后端结果可提供的数值或几何保证。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureExactness {
    /// 允许受控近似，并必须报告误差或召回保证。
    Approximate,
    /// 结果可以过度包含，但不得漏掉真实候选。
    Conservative,
    /// 在声明的数值模型内保持精确语义。
    Exact,
}

/// 后端的数据驻留方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureMemoryModel {
    /// 全部数据常驻内存。
    Resident,
    /// 数据按稳定块加载和回收。
    Chunked,
    /// 支持分页、映射文件或远端流式访问。
    OutOfCore,
}

/// 并发读取与可复现性保证。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureDeterminism {
    /// 不承诺跨运行稳定顺序。
    BestEffort,
    /// 相同输入与策略产生稳定拓扑和结果顺序。
    Stable,
    /// 在声明的平台范围内提供位级可复现结果。
    Bitwise,
}

/// 叶级后端除算法能力外必须声明的工程保证。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureBackendGuarantees {
    /// 后端最高可提供的精确性。
    pub exactness: StructureExactness,
    /// 后端的可复现等级。
    pub determinism: StructureDeterminism,
    /// 是否允许多个读取者并发访问同一已发布快照。
    pub concurrent_readers: bool,
    /// 是否支持取消后不发布部分构建结果。
    pub atomic_publication: bool,
}

/// owner crate 提交给组合注册表的完整叶级登记。
pub struct StructureBackendRegistration<'a> {
    /// 唯一叶级目录。
    pub catalog: LeafStructureCatalog,
    /// 顶层结构领域。
    pub domain: StructureDomainId,
    /// 现有通用后端描述符。
    pub backend: &'a dyn LeafStructureBackend,
    /// 支持的数据驻留方式，至少包含一项。
    pub memory_models: &'static [StructureMemoryModel],
    /// 工程保证。
    pub guarantees: StructureBackendGuarantees,
}

/// 与具体 CAD、碰撞或网格业务无关的一项结构需求。
#[derive(Debug, Clone, Copy)]
pub struct StructureRequirement<'a> {
    /// 需求的稳定语义 ID，用于诊断、遥测和策略持久化。
    pub semantic_id: &'static str,
    /// 所属顶层结构领域。
    pub domain: StructureDomainId,
    /// 可选首选族 ID；不作为硬编码后端类型。
    pub preferred_family: Option<&'static str>,
    /// 必须完整满足的能力集合。
    pub required_capabilities: &'a [StructureCapability],
    /// 按偏好顺序排列的可接受更新模型。
    pub accepted_updates: &'a [StructureUpdateModel],
    /// 需要的维度；`None` 表示不以欧氏维度约束。
    pub dimensionality: Option<StructureDimensionality>,
    /// 按偏好顺序排列的可接受驻留方式；空切片表示不限。
    pub accepted_memory_models: &'a [StructureMemoryModel],
    /// 最低精确性要求。
    pub minimum_exactness: StructureExactness,
    /// 最低交付成熟度。
    pub minimum_maturity: LeafBackendMaturity,
    /// 是否要求至少稳定可复现。
    pub deterministic: bool,
    /// 是否要求并发读取已发布快照。
    pub concurrent_readers: bool,
    /// 是否要求事务式原子发布。
    pub atomic_publication: bool,
}

/// 一个领域场景到一项中立结构需求的适配器。
///
/// 复杂场景通过多个小适配器组合，禁止在通用选择器中匹配 CAD 类型。
pub trait StructureScenarioAdapter<Scenario> {
    /// 将场景描述转换为后端无关需求。
    fn requirement<'a>(&self, scenario: &'a Scenario) -> StructureRequirement<'a>;
}

/// 后端不满足需求时的稳定原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureCompatibilityIssue {
    /// 顶层结构领域不一致。
    DomainMismatch,
    /// 缺少必需能力。
    MissingCapability(StructureCapability),
    /// 不支持任何可接受更新模型。
    UnsupportedUpdateModel,
    /// 不支持所需维度。
    UnsupportedDimensionality,
    /// 不支持任何可接受驻留方式。
    UnsupportedMemoryModel,
    /// 精确性不足。
    InsufficientExactness,
    /// 后端成熟度不足。
    InsufficientMaturity,
    /// 可复现等级不足。
    InsufficientDeterminism,
    /// 不支持并发快照读取。
    ConcurrentReadUnsupported,
    /// 不支持事务式原子发布。
    AtomicPublicationUnsupported,
}

/// 通过硬兼容检查后供基准策略排序的事实，不虚构静态性能分数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureCompatibility {
    /// 首选族是否命中；未指定首选族时为 `true`。
    pub preferred_family_matched: bool,
    /// 命中的更新模型偏好序号。
    pub update_preference: usize,
    /// 命中的驻留模型偏好序号，需求不限时为零。
    pub memory_preference: usize,
}

/// 可替换的结构后端硬兼容策略。
pub trait StructureSelectionPolicy {
    /// 检查登记是否满足需求，并返回后续基准排序所需事实。
    fn evaluate(
        &self,
        registration: &StructureBackendRegistration<'_>,
        requirement: StructureRequirement<'_>,
    ) -> Result<StructureCompatibility, StructureCompatibilityIssue>;
}

/// 默认能力优先策略，仅做可证明的硬过滤，不猜测运行时性能。
#[derive(Debug, Clone, Copy, Default)]
pub struct CapabilityFirstStructurePolicy;

impl StructureSelectionPolicy for CapabilityFirstStructurePolicy {
    fn evaluate(
        &self,
        registration: &StructureBackendRegistration<'_>,
        requirement: StructureRequirement<'_>,
    ) -> Result<StructureCompatibility, StructureCompatibilityIssue> {
        if registration.domain != requirement.domain {
            return Err(StructureCompatibilityIssue::DomainMismatch);
        }
        for capability in requirement.required_capabilities {
            if !supports_capability(registration.backend, *capability) {
                return Err(StructureCompatibilityIssue::MissingCapability(*capability));
            }
        }
        let update_preference = requirement
            .accepted_updates
            .iter()
            .position(|value| *value == registration.backend.update_model())
            .ok_or(StructureCompatibilityIssue::UnsupportedUpdateModel)?;
        if !supports_dimension(
            registration.backend.dimensionality(),
            requirement.dimensionality,
        ) {
            return Err(StructureCompatibilityIssue::UnsupportedDimensionality);
        }
        let memory_preference = if requirement.accepted_memory_models.is_empty() {
            0
        } else {
            requirement
                .accepted_memory_models
                .iter()
                .position(|required| registration.memory_models.contains(required))
                .ok_or(StructureCompatibilityIssue::UnsupportedMemoryModel)?
        };
        if exactness_rank(registration.guarantees.exactness)
            < exactness_rank(requirement.minimum_exactness)
        {
            return Err(StructureCompatibilityIssue::InsufficientExactness);
        }
        if maturity_rank(registration.backend.maturity())
            < maturity_rank(requirement.minimum_maturity)
        {
            return Err(StructureCompatibilityIssue::InsufficientMaturity);
        }
        if requirement.deterministic
            && registration.guarantees.determinism == StructureDeterminism::BestEffort
        {
            return Err(StructureCompatibilityIssue::InsufficientDeterminism);
        }
        if requirement.concurrent_readers && !registration.guarantees.concurrent_readers {
            return Err(StructureCompatibilityIssue::ConcurrentReadUnsupported);
        }
        if requirement.atomic_publication && !registration.guarantees.atomic_publication {
            return Err(StructureCompatibilityIssue::AtomicPublicationUnsupported);
        }
        Ok(StructureCompatibility {
            preferred_family_matched: requirement
                .preferred_family
                .is_none_or(|family| family == registration.backend.family_id()),
            update_preference,
            memory_preference,
        })
    }
}

fn supports_capability(backend: &dyn LeafStructureBackend, required: StructureCapability) -> bool {
    (0..backend.capability_count()).any(|index| backend.capability(index) == Some(required))
}

fn supports_dimension(
    backend: StructureDimensionality,
    required: Option<StructureDimensionality>,
) -> bool {
    required
        .is_none_or(|required| backend == StructureDimensionality::Arbitrary || backend == required)
}

const fn exactness_rank(value: StructureExactness) -> u8 {
    match value {
        StructureExactness::Approximate => 0,
        StructureExactness::Conservative => 1,
        StructureExactness::Exact => 2,
    }
}

const fn maturity_rank(value: LeafBackendMaturity) -> u8 {
    match value {
        LeafBackendMaturity::Planned => 0,
        LeafBackendMaturity::Experimental => 1,
        LeafBackendMaturity::Available => 2,
    }
}
