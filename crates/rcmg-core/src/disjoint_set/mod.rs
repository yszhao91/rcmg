//! 连通分量并查集族。
//!
//! 标准版本使用路径压缩；回滚版本保持可逆历史，二者更新语义不同，禁止由运行时开关
//! 混在同一实现中。当前类型使用紧凑索引，领域稳定 ID 由上层适配器映射。

mod offline;
mod rollback;
mod standard;

pub use offline::{
    DynamicConnectivityAnswer, DynamicConnectivityOperation, OfflineDynamicConnectivityError,
    solve_offline_dynamic_connectivity,
};
pub use rollback::{RollbackDisjointSet, RollbackSnapshot};
pub use standard::DisjointSet;

/// 并查集访问或快照错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisjointSetError {
    /// 索引不属于当前结构。
    IndexOutOfBounds {
        /// 请求的索引。
        index: usize,
        /// 当前元素数量。
        len: usize,
    },
    /// 快照不属于当前历史前缀或已被分支修改失效。
    InvalidSnapshot,
}
