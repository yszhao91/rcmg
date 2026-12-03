//! 空间结构族的运行合同。
//!
//! 根目录回答“由谁实现什么能力”，本模块回答“结果可被怎样使用”。它防止近似检索
//! 冒充精确几何，也防止把驻留内存索引包装成伪外存结构。

use super::{PROFESSIONAL_CAD_REQUIRED_SPATIAL_FAMILIES, structure_family};

/// 查询结果的正确性边界。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialResultContract {
    /// 查询返回精确结果，仍需遵守调用方容差模型。
    Exact,
    /// 只返回无漏检的候选，领域窄相负责最终判定。
    ConservativeCandidates,
    /// 允许漏检或排序误差，必须附带可测量的质量报告。
    ApproximateWithQualityReport,
    /// 返回离散场近似，必须携带分辨率或误差界。
    SampledFieldWithErrorBound,
}

/// 索引数据的驻留与加载合同。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialResidencyContract {
    Resident,
    ChunkedResident,
    OutOfCore,
}

/// 一个结构族在组合查询管线中的职责。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialCompositionRole {
    CandidateGenerator,
    ExactNeighbourQuery,
    ApproximateRetriever,
    DynamicBroadPhase,
    PointLocator,
    ParameterDomainAccelerator,
    FieldProxy,
    TemporalFilter,
    SpatialOrdering,
    StreamingHierarchy,
}

/// 可被 CLI、AI 和运行时策略读取的结构族使用合同。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialOperationalContract {
    pub family_id: &'static str,
    pub result: SpatialResultContract,
    pub residency: SpatialResidencyContract,
    pub role: SpatialCompositionRole,
    /// 选择与运行诊断必须提供的证据，不能用单一“更快”分数替代。
    pub required_evidence: &'static [&'static str],
    /// 调用方不得作出的能力声明。
    pub forbidden_claim: &'static str,
}

const fn c(
    family_id: &'static str,
    result: SpatialResultContract,
    residency: SpatialResidencyContract,
    role: SpatialCompositionRole,
    required_evidence: &'static [&'static str],
    forbidden_claim: &'static str,
) -> SpatialOperationalContract {
    SpatialOperationalContract {
        family_id,
        result,
        residency,
        role,
        required_evidence,
        forbidden_claim,
    }
}

use SpatialCompositionRole as Role;
use SpatialResidencyContract as Residency;
use SpatialResultContract as ResultContract;

/// 所有专业 CAD 必需空间结构族的运行合同。
pub const RCMG_SPATIAL_OPERATIONAL_CONTRACTS: &[SpatialOperationalContract] = &[
    c(
        "spatial.bounds_hierarchy",
        ResultContract::ConservativeCandidates,
        Residency::Resident,
        Role::CandidateGenerator,
        &["构建时间", "遍历节点数", "包围重叠率", "refit 退化率"],
        "不得把包围体命中当作几何相交",
    ),
    c(
        "spatial.nearest_metric",
        ResultContract::Exact,
        Residency::Resident,
        Role::ExactNeighbourQuery,
        &["距离度量", "维数", "访问节点数", "容差"],
        "不得在没有证明时声明高维性能稳定",
    ),
    c(
        "spatial.approximate_nearest",
        ResultContract::ApproximateWithQualityReport,
        Residency::Resident,
        Role::ApproximateRetriever,
        &["recall@k", "近似距离比", "延迟分位数", "内存", "随机种子"],
        "不得直接用于吸附、拓扑或碰撞最终判定",
    ),
    c(
        "spatial.region_tree",
        ResultContract::ConservativeCandidates,
        Residency::Resident,
        Role::CandidateGenerator,
        &["节点重叠率", "范围选择率", "更新放大"],
        "不得替代平面 subdivision 拓扑",
    ),
    c(
        "spatial.grid_hash",
        ResultContract::ConservativeCandidates,
        Residency::Resident,
        Role::DynamicBroadPhase,
        &["单元尺寸", "桶冲突", "尺度跨度", "候选放大"],
        "不得宣称对任意尺度分布稳定",
    ),
    c(
        "spatial.interval_scan",
        ResultContract::Exact,
        Residency::Resident,
        Role::CandidateGenerator,
        &["端点策略", "区间闭开语义", "活动集规模"],
        "不得替代多维空间索引",
    ),
    c(
        "spatial.point_location",
        ResultContract::Exact,
        Residency::Resident,
        Role::PointLocator,
        &["谓词策略", "边界命中规则", "退化处理"],
        "不得用浮点射线奇偶规则冒充认证定位",
    ),
    c(
        "spatial.voxel_field",
        ResultContract::SampledFieldWithErrorBound,
        Residency::ChunkedResident,
        Role::FieldProxy,
        &["体素尺寸", "窄带宽度", "插值误差", "活跃块预算"],
        "不得冒充权威 B-Rep 或精确距离",
    ),
    c(
        "spatial.temporal",
        ResultContract::ConservativeCandidates,
        Residency::Resident,
        Role::TemporalFilter,
        &["时间窗", "运动包围误差", "事件顺序", "证书失效规则"],
        "不得用离散采样证明连续无碰撞",
    ),
    c(
        "spatial.space_partition",
        ResultContract::ConservativeCandidates,
        Residency::Resident,
        Role::PointLocator,
        &["分类谓词", "分裂增长率", "退化回退"],
        "不得把网格 BSP 分类当作精确实体布尔",
    ),
    c(
        "spatial.ordering",
        ResultContract::Exact,
        Residency::Resident,
        Role::SpatialOrdering,
        &["量化范围", "位深", "稳定排序规则", "局部性指标"],
        "不得把空间顺序当作邻近证明",
    ),
    c(
        "spatial.out_of_core",
        ResultContract::ConservativeCandidates,
        Residency::OutOfCore,
        Role::StreamingHierarchy,
        &["页大小", "I/O 次数", "缓存命中率", "预取放大", "快照一致性"],
        "不得把序列化文件称为外存索引",
    ),
    c(
        "parameter.curve",
        ResultContract::ConservativeCandidates,
        Residency::Resident,
        Role::ParameterDomainAccelerator,
        &["参数区间", "误差界", "单调分段", "终止条件"],
        "不得跳过精确曲线求值与复核",
    ),
    c(
        "parameter.surface",
        ResultContract::ConservativeCandidates,
        Residency::Resident,
        Role::ParameterDomainAccelerator,
        &["UV patch 界", "周期缝", "极点规则", "裁剪误差"],
        "不得把 UV 包围命中当作曲面命中",
    ),
];

/// 运行合同目录问题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpatialOperationalContractIssue {
    DuplicateFamily(&'static str),
    UnknownFamily(&'static str),
    MissingRequiredFamily(&'static str),
    MissingEvidence(&'static str),
}

/// 审计每个必需空间结构族都有唯一、可诊断的使用合同。
#[must_use]
pub fn validate_spatial_operational_contracts() -> Vec<SpatialOperationalContractIssue> {
    let mut issues = Vec::new();
    for (index, contract) in RCMG_SPATIAL_OPERATIONAL_CONTRACTS.iter().enumerate() {
        if RCMG_SPATIAL_OPERATIONAL_CONTRACTS[..index]
            .iter()
            .any(|other| other.family_id == contract.family_id)
        {
            issues.push(SpatialOperationalContractIssue::DuplicateFamily(
                contract.family_id,
            ));
        }
        if structure_family(contract.family_id).is_none() {
            issues.push(SpatialOperationalContractIssue::UnknownFamily(
                contract.family_id,
            ));
        }
        if contract.required_evidence.is_empty() {
            issues.push(SpatialOperationalContractIssue::MissingEvidence(
                contract.family_id,
            ));
        }
    }
    for &family_id in PROFESSIONAL_CAD_REQUIRED_SPATIAL_FAMILIES {
        if spatial_operational_contract(family_id).is_none() {
            issues.push(SpatialOperationalContractIssue::MissingRequiredFamily(
                family_id,
            ));
        }
    }
    issues
}

/// 按稳定结构族标识查询运行合同。
#[must_use]
pub fn spatial_operational_contract(
    family_id: &str,
) -> Option<&'static SpatialOperationalContract> {
    RCMG_SPATIAL_OPERATIONAL_CONTRACTS
        .iter()
        .find(|contract| contract.family_id == family_id)
}
