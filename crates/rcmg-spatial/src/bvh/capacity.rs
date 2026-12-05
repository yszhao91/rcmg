//! 原BVH自身报告实际堆容量；上层不凭节点长度猜测分配量。
use super::{BVH, BVHNode};

impl BVH {
    /// Median构造的保守逻辑堆上界：调用方有效AABB切片、树内AABB、
    /// 输入序号、叶序号、稳定排序暂存和最大节点容量。非Median不得套用。
    /// 不含调用方额外预留空间、栈或系统分配器额外开销；无全局准入门槛。
    pub fn median_build_capacity_bound(count: usize) -> Option<u64> {
        if count == 0 {
            return Some(0);
        }
        let count = u64::try_from(count).ok()?;
        let nodes = count.checked_mul(2)?.checked_sub(1)?;
        let per_entry = 2 * core::mem::size_of::<rcmg_geometry::AABB>() as u64
            + 4 * core::mem::size_of::<usize>() as u64;
        count
            .max(4)
            .checked_mul(per_entry)?
            .checked_add(nodes.checked_mul(core::mem::size_of::<BVHNode>() as u64)?)
    }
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
