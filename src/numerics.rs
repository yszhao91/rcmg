//! 统一数值计算门面。
//!
//! 新增数值能力必须先放入唯一归属的底层 crate，再从本模块导出。领域 crate 不得拥有
//! 私有的通用数值算法副本。

/// 标量、容差、区间、展开式与多项式能力。
pub mod scalar {
    pub use rcmg_scalar::*;
}
/// 稠密、稀疏线性代数与线性求解能力。
pub mod linalg {
    pub use rcmg_linalg::*;
}
/// 自动微分、数值微分、积分与微分方程能力。
pub mod calculus {
    pub use rcmg_calculus::*;
}
/// 概率统计能力。
pub mod stats {
    pub use rcmg_stats::*;
}
/// 张量存储与计算能力。
pub mod tensor {
    pub use rcmg_tensor::*;
}
/// 无约束、最小二乘与约束优化能力。
pub mod optimization {
    pub use rcmg_optim::*;
}
