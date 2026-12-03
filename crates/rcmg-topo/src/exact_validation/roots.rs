//! 固定维度包含关系的顶层根政策；共享后代合法，不逐根DFS。
mod incidence;
#[cfg(test)]
mod tests;
mod types;

use super::ExactTopologyEntity as Entity;
use crate::BRepTopology;
use alloc::vec;
use incidence::Incidence;
/// 闭壳作为几何表面根的显式政策；不改变Solid内部完整性审核。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExactBRepRootPolicy {
    /// 保持原合同：声明closed壳必须由Solid拥有。
    #[default]
    RequireSolidOwner,
    /// 显式曲面作者可拥有闭Shell根；仍须独立通过完整几何/拓扑验证。
    AllowClosedShellRoots,
}
pub use types::{ExactBRepRootError, ExactBRepRootOwnership, ExactBRepRootStats};

/// 验证显式顶层根；根必须恰为包含图的极大元素，不能重复声明其后代。
/// 只检查所有权，不代替引用数值、闭环、流形和实体几何验证。
/// 固定维度有向图无循环；一次关联标记和一次稠密扫描，O(N+incidence)。
pub fn validate_exact_brep_roots(
    topology: &BRepTopology,
    roots: &[Entity],
) -> Result<ExactBRepRootOwnership, ExactBRepRootError> {
    validate_exact_brep_roots_with_policy(topology, roots, ExactBRepRootPolicy::RequireSolidOwner)
}

/// 与默认验证共享正文；调用者须显式指定闭壳几何根政策。
pub fn validate_exact_brep_roots_with_policy(
    topology: &BRepTopology,
    roots: &[Entity],
    policy: ExactBRepRootPolicy,
) -> Result<ExactBRepRootOwnership, ExactBRepRootError> {
    let graph = Incidence::new(topology, policy)?;
    let mut declared = vec![false; graph.layout.total];
    for &root in roots {
        let slot = graph.layout.slot(root)?;
        if core::mem::replace(&mut declared[slot], true) {
            return Err(ExactBRepRootError::DuplicateRoot(root));
        }
        if graph.has_parent[slot] {
            return Err(ExactBRepRootError::RedundantRoot(root));
        }
    }
    for (slot, &has_parent) in graph.has_parent.iter().enumerate() {
        if !has_parent && !declared[slot] {
            return Err(ExactBRepRootError::MissingRoot(graph.layout.entity(slot)));
        }
    }
    Ok(ExactBRepRootOwnership {
        roots: roots.to_vec(),
        declared,
        layout: graph.layout,
        stats: graph.stats,
    })
}

/// 从已通过调用方完整几何验证的拓扑推导顶层根，不改变原来源。
/// 此入口不能用来把受损旧作者的孤立物自动收留为合法来源。
pub fn infer_exact_brep_roots(
    topology: &BRepTopology,
) -> Result<ExactBRepRootOwnership, ExactBRepRootError> {
    infer_exact_brep_roots_with_policy(topology, ExactBRepRootPolicy::RequireSolidOwner)
}

/// 与默认根推导共享正文；不因显式政策跳过调用方完整几何审核。
pub fn infer_exact_brep_roots_with_policy(
    topology: &BRepTopology,
    policy: ExactBRepRootPolicy,
) -> Result<ExactBRepRootOwnership, ExactBRepRootError> {
    let graph = Incidence::new(topology, policy)?;
    let declared = graph.has_parent.iter().map(|parent| !parent).collect();
    let roots = graph
        .has_parent
        .iter()
        .enumerate()
        .filter(|(_, parent)| !**parent)
        .map(|(slot, _)| graph.layout.entity(slot))
        .collect();
    Ok(ExactBRepRootOwnership {
        roots,
        declared,
        layout: graph.layout,
        stats: graph.stats,
    })
}
