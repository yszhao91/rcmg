//! 物化映射注册表与派生输出视图的同步。

use super::MaterializedOperandFaceChain;
use crate::MaterializedIntersectionEdge;

/// 向权威注册表追加此前不存在的映射；已有映射保留其完整参数对应证书。
pub(super) fn extend_unique(
    authoritative: &mut Vec<MaterializedIntersectionEdge>,
    mappings: impl IntoIterator<Item = MaterializedIntersectionEdge>,
) {
    for mapping in mappings {
        if authoritative
            .iter()
            .any(|existing| same_authoritative_mapping(existing, &mapping))
        {
            continue;
        }
        authoritative.push(mapping);
    }
}

pub(super) fn same_authoritative_mapping(
    first: &MaterializedIntersectionEdge,
    second: &MaterializedIntersectionEdge,
) -> bool {
    first.graph_edge == second.graph_edge
        && first.graph_subrange.0.to_bits() == second.graph_subrange.0.to_bits()
        && first.graph_subrange.1.to_bits() == second.graph_subrange.1.to_bits()
        && first.parent_edge == second.parent_edge
        && first.strand_id == second.strand_id
        && first.brep_edge == second.brep_edge
        && first.brep_subrange.0.to_bits() == second.brep_subrange.0.to_bits()
        && first.brep_subrange.1.to_bits() == second.brep_subrange.1.to_bits()
        && first.reversed == second.reversed
        && first.operand == second.operand
        && first.source_face == second.source_face
        && first.first_face == second.first_face
        && first.second_face == second.second_face
}

/// `authoritative` 是本次操作数物化的唯一映射注册表；链记录和复用列表只是
/// 面向诊断与输出的派生视图。拓扑切边迁移注册表后，在提交前统一刷新副本。
pub(super) fn synchronize(
    chains: &mut [MaterializedOperandFaceChain],
    reused: &mut [MaterializedIntersectionEdge],
    authoritative: &[MaterializedIntersectionEdge],
) {
    for chain in chains {
        synchronize_slice(&mut chain.edges, authoritative);
        synchronize_slice(&mut chain.reused_edges, authoritative);
    }
    synchronize_slice(reused, authoritative);
}

fn synchronize_slice(
    mappings: &mut [MaterializedIntersectionEdge],
    authoritative: &[MaterializedIntersectionEdge],
) {
    for mapping in mappings {
        if let Some(current) = authoritative
            .iter()
            .find(|candidate| same_identity(candidate, mapping))
        {
            *mapping = current.clone();
        }
    }
}

fn same_identity(
    first: &MaterializedIntersectionEdge,
    second: &MaterializedIntersectionEdge,
) -> bool {
    first.graph_edge == second.graph_edge
        && first.parent_edge == second.parent_edge
        && first.strand_id == second.strand_id
        && first.operand == second.operand
        && first.source_face == second.source_face
        && first.first_face == second.first_face
        && first.second_face == second.second_face
}
