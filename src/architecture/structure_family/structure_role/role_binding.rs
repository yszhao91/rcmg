//! 结构职责到真实 family catalog 的无状态绑定。

use std::collections::BTreeSet;

use super::{
    entries::RCMG_STRUCTURE_ROLE_CATALOG,
    query::structure_role,
    scenario_delivery::{StructureRoleDeliveryCounts, StructureRoleDeliveryResolver},
    types::StructureRole,
};

/// 一个职责可由多个结构族共同提供。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureRoleFamilyBinding {
    /// 被结构族共同实现的稳定职责。
    pub role: StructureRole,
    /// 稳定 family ID；不在这里复制后端或成熟度。
    pub family_ids: &'static [&'static str],
}

/// 由根 family catalog 和叶级 catalog 的统一适配器实现。
pub trait StructureFamilyDeliveryResolver {
    /// `None` 表示 family ID 未登记，而不是暂未实现。
    fn family_delivery_counts(&self, family_id: &str) -> Option<StructureRoleDeliveryCounts>;
}

/// 把 family 交付状态聚合为职责交付状态的适配器。
pub struct BoundStructureRoleDeliveryResolver<'a, Resolver: ?Sized> {
    bindings: &'a [StructureRoleFamilyBinding],
    families: &'a Resolver,
}

impl<'a, Resolver: ?Sized> BoundStructureRoleDeliveryResolver<'a, Resolver> {
    /// 使用无状态绑定表和 family 交付解析器创建职责解析器。
    pub const fn new(bindings: &'a [StructureRoleFamilyBinding], families: &'a Resolver) -> Self {
        Self { bindings, families }
    }
}

impl<Resolver> StructureRoleDeliveryResolver for BoundStructureRoleDeliveryResolver<'_, Resolver>
where
    Resolver: StructureFamilyDeliveryResolver + ?Sized,
{
    fn delivery_counts(&self, role: StructureRole) -> StructureRoleDeliveryCounts {
        let mut total = StructureRoleDeliveryCounts::default();
        for family_id in self
            .bindings
            .iter()
            .filter(|binding| binding.role == role)
            .flat_map(|binding| binding.family_ids.iter())
        {
            if let Some(counts) = self.families.family_delivery_counts(family_id) {
                total.available = total.available.saturating_add(counts.available);
                total.experimental = total.experimental.saturating_add(counts.experimental);
                total.planned = total.planned.saturating_add(counts.planned);
            }
        }
        total
    }
}

/// 职责与 family 绑定问题。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureRoleFamilyBindingIssueKind {
    /// 绑定引用了未登记职责。
    UnknownRole,
    /// 已登记职责没有任何 family 绑定。
    MissingRoleBinding,
    /// 同一职责出现多条绑定。
    DuplicateRoleBinding,
    /// 绑定没有任何 family ID。
    EmptyFamilySet,
    /// family ID 为空白字符串。
    BlankFamilyId,
    /// 同一绑定重复引用 family。
    DuplicateFamily,
    /// 绑定引用了未登记 family。
    UnknownFamily,
}

/// 一个职责与 family 绑定问题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureRoleFamilyBindingIssue {
    /// 问题类别。
    pub kind: StructureRoleFamilyBindingIssueKind,
    /// 发生问题的稳定职责。
    pub role: StructureRole,
    /// 关联 family ID；职责级问题为 `None`。
    pub family_id: Option<&'static str>,
}

/// 验证职责绑定只引用统一目录中存在的 role 和 family。
pub fn validate_structure_role_family_bindings(
    bindings: &[StructureRoleFamilyBinding],
    families: &impl StructureFamilyDeliveryResolver,
) -> Result<(), Vec<StructureRoleFamilyBindingIssue>> {
    let mut issues = Vec::new();
    let mut roles = BTreeSet::new();
    for binding in bindings {
        if structure_role(binding.role).is_none() {
            issues.push(StructureRoleFamilyBindingIssue {
                kind: StructureRoleFamilyBindingIssueKind::UnknownRole,
                role: binding.role,
                family_id: None,
            });
        }
        if !roles.insert(binding.role) {
            issues.push(StructureRoleFamilyBindingIssue {
                kind: StructureRoleFamilyBindingIssueKind::DuplicateRoleBinding,
                role: binding.role,
                family_id: None,
            });
        }
        if binding.family_ids.is_empty() {
            issues.push(StructureRoleFamilyBindingIssue {
                kind: StructureRoleFamilyBindingIssueKind::EmptyFamilySet,
                role: binding.role,
                family_id: None,
            });
        }
        let mut family_ids = BTreeSet::new();
        for family_id in binding.family_ids {
            if family_id.trim().is_empty() {
                issues.push(StructureRoleFamilyBindingIssue {
                    kind: StructureRoleFamilyBindingIssueKind::BlankFamilyId,
                    role: binding.role,
                    family_id: Some(family_id),
                });
                continue;
            }
            if !family_ids.insert(*family_id) {
                issues.push(StructureRoleFamilyBindingIssue {
                    kind: StructureRoleFamilyBindingIssueKind::DuplicateFamily,
                    role: binding.role,
                    family_id: Some(family_id),
                });
            }
            if families.family_delivery_counts(family_id).is_none() {
                issues.push(StructureRoleFamilyBindingIssue {
                    kind: StructureRoleFamilyBindingIssueKind::UnknownFamily,
                    role: binding.role,
                    family_id: Some(family_id),
                });
            }
        }
    }
    for descriptor in RCMG_STRUCTURE_ROLE_CATALOG {
        if !roles.contains(&descriptor.role) {
            issues.push(StructureRoleFamilyBindingIssue {
                kind: StructureRoleFamilyBindingIssueKind::MissingRoleBinding,
                role: descriptor.role,
                family_id: None,
            });
        }
    }
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}
