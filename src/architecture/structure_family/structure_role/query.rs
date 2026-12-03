use super::{
    entries::RCMG_STRUCTURE_ROLE_CATALOG,
    types::{StructureProperty, StructureRole, StructureRoleDescriptor, StructureRoleDomain},
};

/// 按职责取得架构描述。
pub fn structure_role(role: StructureRole) -> Option<&'static StructureRoleDescriptor> {
    RCMG_STRUCTURE_ROLE_CATALOG
        .iter()
        .find(|descriptor| descriptor.role == role)
}

/// 查询某个问题域中的全部基础结构职责。
pub fn structure_roles_in_domain(
    domain: StructureRoleDomain,
) -> impl Iterator<Item = &'static StructureRoleDescriptor> {
    RCMG_STRUCTURE_ROLE_CATALOG
        .iter()
        .filter(move |descriptor| descriptor.domain == domain)
}

/// 查询要求某项结构性质的全部职责。
pub fn structure_roles_requiring(
    property: StructureProperty,
) -> impl Iterator<Item = &'static StructureRoleDescriptor> {
    RCMG_STRUCTURE_ROLE_CATALOG
        .iter()
        .filter(move |descriptor| descriptor.required_properties.contains(&property))
}
