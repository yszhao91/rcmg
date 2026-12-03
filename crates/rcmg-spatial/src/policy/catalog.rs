//! 空间结构能力目录的公共契约。
//!
//! 目录回答“有哪些结构、适合什么负载、当前是否实现”；自适应选择器只负责从已接入
//! 统一运行时接口的后端中作选择。二者分离，避免为了登记规划能力而扩大业务匹配分支。

pub use super::catalog_entries::SPATIAL_STRUCTURE_CATALOG;
use rcmg_core::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-spatial` 唯一叶级结构目录身份。
pub const SPATIAL_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-spatial.structures",
    owner_crate: "rcmg-spatial",
    rust_path: "rcmg_spatial::policy::catalog",
};

/// 空间结构的算法家族，而不是具体实现名称。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialStructureFamily {
    BoundsHierarchy,
    MetricNeighborhood,
    ApproximateNeighborhood,
    OrthogonalRange,
    DynamicBroadPhase,
    SpacePartition,
    PointLocation,
    ParametricDomain,
    VoxelField,
    SpatialOrdering,
    Spatiotemporal,
    OutOfCoreHierarchy,
}

/// 目录条目的交付状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialStructureMaturity {
    Implemented,
    Experimental,
    Partial,
    Planned,
}

/// 结构原生支持的查询语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialQueryCapability {
    BoundsOverlap,
    RayCast,
    CandidatePairs,
    Nearest,
    KNearest,
    Radius,
    OrthogonalRange,
    PlaneClassification,
    PointLocation,
    IntervalOverlap,
    ParameterDomain,
    SpatialOrdering,
    ContinuousTime,
    Streaming,
}

/// 一个结构实现可处理的维度范围。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialDimensionality {
    One,
    Two,
    Three,
    Arbitrary,
}

impl SpatialDimensionality {
    pub const fn supports(self, dimensions: u8) -> bool {
        match self {
            Self::One => dimensions == 1,
            Self::Two => dimensions == 2,
            Self::Three => dimensions == 3,
            Self::Arbitrary => dimensions > 0,
        }
    }
}

/// 结构本身支持的主要维护模型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialStructureUpdateModel {
    ImmutableBuild,
    Refit,
    Incremental,
    Kinetic,
    Versioned,
}

/// 内建空间结构的稳定、可机器查询描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialStructureDescriptor {
    pub id: &'static str,
    pub family: SpatialStructureFamily,
    pub maturity: SpatialStructureMaturity,
    pub dimensions: SpatialDimensionality,
    pub update_model: SpatialStructureUpdateModel,
    pub queries: &'static [SpatialQueryCapability],
    /// 已实现条目的唯一源码模块；规划条目为 `None`。
    pub implementation_module: Option<&'static str>,
    pub strengths: &'static str,
    pub limitations: &'static str,
    pub cad_workloads: &'static str,
}

impl SpatialStructureDescriptor {
    pub fn supports(&self, query: SpatialQueryCapability, dimensions: u8) -> bool {
        self.dimensions.supports(dimensions) && self.queries.contains(&query)
    }

    pub const fn is_implemented(&self) -> bool {
        !matches!(self.maturity, SpatialStructureMaturity::Planned)
            && self.implementation_module.is_some()
    }
}

impl LeafStructureBackend for SpatialStructureDescriptor {
    fn id(&self) -> &'static str {
        self.id
    }

    fn family_id(&self) -> &'static str {
        match self.family {
            SpatialStructureFamily::BoundsHierarchy => "spatial.bounds_hierarchy",
            SpatialStructureFamily::MetricNeighborhood => "spatial.nearest_metric",
            SpatialStructureFamily::ApproximateNeighborhood => "spatial.approximate_nearest",
            SpatialStructureFamily::OrthogonalRange => "spatial.region_tree",
            SpatialStructureFamily::DynamicBroadPhase => match self.id {
                "broad_phase.dynamic_aabb_tree" => "spatial.bounds_hierarchy",
                "broad_phase.sweep_and_prune" => "spatial.interval_scan",
                _ => "spatial.grid_hash",
            },
            SpatialStructureFamily::SpacePartition => "spatial.space_partition",
            SpatialStructureFamily::PointLocation => match self.dimensions {
                SpatialDimensionality::One => "spatial.interval_scan",
                _ => "spatial.point_location",
            },
            SpatialStructureFamily::ParametricDomain => match self.dimensions {
                SpatialDimensionality::One => "parameter.curve",
                _ => "parameter.surface",
            },
            SpatialStructureFamily::VoxelField => "spatial.voxel_field",
            SpatialStructureFamily::SpatialOrdering => "spatial.ordering",
            SpatialStructureFamily::Spatiotemporal => "spatial.temporal",
            SpatialStructureFamily::OutOfCoreHierarchy => "spatial.out_of_core",
        }
    }

    fn display_name(&self) -> &'static str {
        self.id
    }

    fn maturity(&self) -> LeafBackendMaturity {
        match self.maturity {
            SpatialStructureMaturity::Implemented => LeafBackendMaturity::Available,
            SpatialStructureMaturity::Experimental => LeafBackendMaturity::Experimental,
            SpatialStructureMaturity::Partial => LeafBackendMaturity::Experimental,
            SpatialStructureMaturity::Planned => LeafBackendMaturity::Planned,
        }
    }

    fn implementation_type(&self) -> Option<&'static str> {
        self.implementation_module
    }

    fn update_model(&self) -> StructureUpdateModel {
        match self.update_model {
            SpatialStructureUpdateModel::ImmutableBuild => StructureUpdateModel::ImmutableBuild,
            SpatialStructureUpdateModel::Refit => StructureUpdateModel::Refit,
            SpatialStructureUpdateModel::Incremental => StructureUpdateModel::Incremental,
            SpatialStructureUpdateModel::Kinetic => StructureUpdateModel::Kinetic,
            SpatialStructureUpdateModel::Versioned => StructureUpdateModel::Versioned,
        }
    }

    fn dimensionality(&self) -> StructureDimensionality {
        match self.dimensions {
            SpatialDimensionality::One => StructureDimensionality::One,
            SpatialDimensionality::Two => StructureDimensionality::Two,
            SpatialDimensionality::Three => StructureDimensionality::Three,
            SpatialDimensionality::Arbitrary => StructureDimensionality::Arbitrary,
        }
    }

    fn capability_count(&self) -> usize {
        self.queries.len()
    }

    fn capability(&self, index: usize) -> Option<StructureCapability> {
        self.queries.get(index).map(|query| match query {
            SpatialQueryCapability::BoundsOverlap
            | SpatialQueryCapability::Radius
            | SpatialQueryCapability::OrthogonalRange => StructureCapability::BoundsRange,
            SpatialQueryCapability::RayCast => StructureCapability::RayCast,
            SpatialQueryCapability::CandidatePairs => StructureCapability::PairBroadPhase,
            SpatialQueryCapability::Nearest => StructureCapability::Nearest,
            SpatialQueryCapability::KNearest => StructureCapability::KNearest,
            SpatialQueryCapability::PlaneClassification | SpatialQueryCapability::PointLocation => {
                StructureCapability::PointLocation
            }
            SpatialQueryCapability::IntervalOverlap => StructureCapability::IntervalStabbing,
            SpatialQueryCapability::ParameterDomain => StructureCapability::ParameterLookup,
            SpatialQueryCapability::SpatialOrdering => StructureCapability::SpatialOrdering,
            SpatialQueryCapability::ContinuousTime => StructureCapability::TimeWindow,
            SpatialQueryCapability::Streaming => StructureCapability::OutOfCoreAccess,
        })
    }

    fn workload_tags(&self) -> &'static str {
        self.cad_workloads
    }
}

/// 目录过滤条件。场景适配器用它发现候选结构，再由策略器或基准数据完成最终选择。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpatialStructureRequirements {
    pub family: Option<SpatialStructureFamily>,
    pub query: Option<SpatialQueryCapability>,
    pub dimensions: Option<u8>,
    pub require_implemented: bool,
}

impl SpatialStructureRequirements {
    pub fn matches(self, descriptor: &SpatialStructureDescriptor) -> bool {
        self.family.is_none_or(|family| descriptor.family == family)
            && self
                .query
                .is_none_or(|query| descriptor.queries.contains(&query))
            && self
                .dimensions
                .is_none_or(|dimensions| descriptor.dimensions.supports(dimensions))
            && (!self.require_implemented || descriptor.is_implemented())
    }
}

/// 按稳定 ID 查询结构合同。
pub fn spatial_structure_descriptor(id: &str) -> Option<&'static SpatialStructureDescriptor> {
    SPATIAL_STRUCTURE_CATALOG
        .iter()
        .find(|descriptor| descriptor.id == id)
}

/// 按能力条件发现候选结构，结果保持目录中的确定性顺序。
pub fn spatial_structures(
    requirements: SpatialStructureRequirements,
) -> impl Iterator<Item = &'static SpatialStructureDescriptor> {
    SPATIAL_STRUCTURE_CATALOG
        .iter()
        .filter(move |descriptor| requirements.matches(descriptor))
}
