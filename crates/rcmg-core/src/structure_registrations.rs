//! `rcmg-core` 叶级目录到跨领域结构登记契约的适配。

use crate::structure_catalog::{
    CORE_LEAF_STRUCTURE_CATALOG, CORE_STRUCTURE_CATALOG, CoreStructureDescriptor,
};
use crate::{
    LeafStructureBackend, StructureBackendGuarantees, StructureBackendRegistration,
    StructureDeterminism, StructureExactness, StructureMemoryModel, StructureUpdateModel,
    structure_domain_for_family_id,
};

const RESIDENT: &[StructureMemoryModel] = &[StructureMemoryModel::Resident];
const STREAMING: &[StructureMemoryModel] = &[
    StructureMemoryModel::OutOfCore,
    StructureMemoryModel::Chunked,
];

/// 将核心叶级描述符转换为统一后端登记。
pub fn core_backend_registration(
    descriptor: &'static CoreStructureDescriptor,
) -> StructureBackendRegistration<'static> {
    let family = descriptor.family_id();
    let update = descriptor.update_model();
    StructureBackendRegistration {
        catalog: CORE_LEAF_STRUCTURE_CATALOG,
        domain: structure_domain_for_family_id(family),
        backend: descriptor,
        memory_models: if family.starts_with("storage.") {
            STREAMING
        } else {
            RESIDENT
        },
        guarantees: StructureBackendGuarantees {
            exactness: if family.starts_with("storage.") {
                StructureExactness::Conservative
            } else {
                StructureExactness::Exact
            },
            determinism: StructureDeterminism::Stable,
            concurrent_readers: immutable_or_versioned(update),
            atomic_publication: immutable_or_versioned(update),
        },
    }
}

/// 以稳定目录顺序枚举全部核心结构登记，包括规划条目。
pub fn core_backend_registrations() -> impl Iterator<Item = StructureBackendRegistration<'static>> {
    CORE_STRUCTURE_CATALOG.iter().map(core_backend_registration)
}

const fn immutable_or_versioned(update: StructureUpdateModel) -> bool {
    matches!(
        update,
        StructureUpdateModel::ImmutableBuild | StructureUpdateModel::Versioned
    )
}
