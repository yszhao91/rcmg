//! 单次操作数事务内的边界所有者与映射身份缓存。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, FaceId};

use super::{
    FaceFragmentLineage, FaceFragmentLineageError, leaf_boundary_owners, mapped_reuse,
};
#[derive(Clone, Copy, PartialEq, Eq)]
struct TopologyStamp {
    edges: usize,
    loops: usize,
    faces: usize,
}

struct BoundaryReuseContextEntry {
    source_face: crate::IntersectionFaceRef,
    descendants: Vec<FaceId>,
    topology: TopologyStamp,
    materialized_count: usize,
    prepared: mapped_reuse::PreparedMappedReuse,
}

/// 单次操作数事务内的边界所有者和映射身份索引。
#[derive(Default)]
pub(crate) struct BoundaryReuseContext {
    entries: Vec<BoundaryReuseContextEntry>,
}

impl BoundaryReuseContext {
    /// 创建不持有拓扑引用的事务缓存。
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(super) fn prepare<'a>(
        &'a mut self,
        topology: &BRepTopology,
        lineage: &FaceFragmentLineage,
        materialized: &[crate::MaterializedIntersectionEdge],
    ) -> Result<&'a mapped_reuse::PreparedMappedReuse, FaceFragmentLineageError> {
        let topology_stamp = TopologyStamp {
            edges: topology.edges.len(),
            loops: topology.loops.len(),
            faces: topology.faces.len(),
        };
        let position = self
            .entries
            .iter()
            .position(|entry| entry.source_face == lineage.source_face);
        if let Some(position) = position {
            let reusable = {
                let entry = &self.entries[position];
                entry.topology == topology_stamp
                    && entry.descendants == lineage.descendants()
                    && entry.materialized_count <= materialized.len()
            };
            if reusable {
                let entry = &mut self.entries[position];
                entry.prepared.extend_mappings(
                    materialized,
                    entry.materialized_count,
                    lineage.source_face,
                );
                entry.materialized_count = materialized.len();
                return Ok(&entry.prepared);
            }
            self.entries[position] = build_context_entry(
                topology,
                lineage,
                materialized,
                topology_stamp,
            )?;
            return Ok(&self.entries[position].prepared);
        }
        self.entries.push(build_context_entry(
            topology,
            lineage,
            materialized,
            topology_stamp,
        )?);
        Ok(&self.entries.last().expect("刚插入的边界复用缓存必须存在").prepared)
    }
}

fn build_context_entry(
    topology: &BRepTopology,
    lineage: &FaceFragmentLineage,
    materialized: &[crate::MaterializedIntersectionEdge],
    topology_stamp: TopologyStamp,
) -> Result<BoundaryReuseContextEntry, FaceFragmentLineageError> {
    let owners = leaf_boundary_owners(topology, lineage)?;
    let prepared = mapped_reuse::PreparedMappedReuse::build(
        topology,
        &owners,
        materialized,
        lineage.source_face,
    )?;
    Ok(BoundaryReuseContextEntry {
        source_face: lineage.source_face,
        descendants: lineage.descendants().to_vec(),
        topology: topology_stamp,
        materialized_count: materialized.len(),
        prepared,
    })
}
