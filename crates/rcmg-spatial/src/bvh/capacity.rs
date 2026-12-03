//! 原BVH自身报告实际堆容量；上层不凭节点长度猜测分配量。
use super::{BVH, BVHNode};

impl BVH {
    /// 节点、叶索引及原始包围盒实际堆容量，不含调用者持有的primitive数据。
    pub fn capacity_bytes(&self) -> u64 {
        let mut bytes = self.nodes.capacity() as u64 * core::mem::size_of::<BVHNode>() as u64
            + self.primitive_aabbs.capacity() as u64
                * core::mem::size_of::<rcmg_geometry::AABB>() as u64;
        for node in &self.nodes {
            if let BVHNode::Leaf {
                primitive_indices, ..
            } = node
            {
                bytes = bytes.saturating_add(
                    primitive_indices.capacity() as u64 * core::mem::size_of::<usize>() as u64,
                );
            }
        }
        bytes
    }
}
