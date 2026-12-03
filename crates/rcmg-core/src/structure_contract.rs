//! `rcmg-traits` 结构登记契约的兼容重导出。

pub use rcmg_traits::{
    CapabilityFirstStructurePolicy, LeafBackendMaturity, LeafStructureBackend,
    LeafStructureCatalog, StructureBackendGuarantees, StructureBackendRegistration,
    StructureCapability, StructureCompatibility, StructureCompatibilityIssue, StructureDeterminism,
    StructureDimensionality, StructureDomainId, StructureExactness, StructureMemoryModel,
    StructureRequirement, StructureScenarioAdapter, StructureSelectionPolicy, StructureUpdateModel,
    structure_domain_for_family_id,
};

pub use rcmg_traits::structure_policy::structure_domains;
