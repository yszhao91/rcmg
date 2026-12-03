//! 可跨领域复用的几何与约束算法门面。

/// 通用几何算法。
pub mod generic {
    pub use rcmg_algo::*;
}
/// 空间索引与空间查询。
pub mod spatial {
    pub use rcmg_spatial::*;
}
/// 碰撞检测。
pub mod collision {
    pub use rcmg_collision::*;
}
/// 通用约束与互补问题。
pub mod constraints {
    pub use rcmg_constraints::*;
}
