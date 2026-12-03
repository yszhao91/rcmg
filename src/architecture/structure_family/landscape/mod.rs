//! RCMG 结构家族全景目录。
//!
//! 目录负责治理完整性，现有工作负载选择器负责运行时选型，两者职责分离。

mod audit;
mod catalog;
mod model;
mod routing;
mod use_cases;

pub use audit::{LandscapeAuditIssue, audit_structure_landscape, structure_landscape_is_complete};
pub use catalog::{REQUIRED_STRUCTURE_FAMILIES, families_supporting, structure_family};
pub use model::{
    DeliveryTier, ResidencyModel, StructureCapability, StructureDomain, StructureFamilySpec,
    StructureUseCase, UpdateModel,
};
pub use routing::{
    CapabilityRoute, LandscapeRoutingPolicy, UseCaseRoutePlan, route_all_professional_use_cases,
    route_professional_use_case, route_use_case,
};
pub use use_cases::{PROFESSIONAL_USE_CASES, professional_use_case};
