//! ICP 输出保留旧结果布局；新报告显式区分收敛与额度耗尽。
use rcmg_core::Mat4;

/// ICP 配准结果，保留原公开结构。
#[derive(Debug, Clone)]
pub struct ICPResult {
    /// 源点到目标点的正向刚体变换。
    pub transform: Mat4<f32>,
    /// 返回 transform 的最近对应 RMS，单位随输入坐标。
    pub error: f32,
    /// 实际执行的更新次数。
    pub iterations: usize,
}

/// 正常终止原因；额度耗尽不是收敛证明。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ICPTermination {
    /// 返回变换的残差或相邻更新残差差已达容差。
    Converged,
    /// 已使用全部更新次数，仍返回经过误差复核的有限候选。
    IterationLimit,
}

/// 可恢复错误入口的输出；错误通过 Result 单独返回。
#[derive(Debug, Clone)]
pub struct ICPReport {
    /// 原结构形式的候选及其真实误差。
    pub result: ICPResult,
    /// 当前候选如何终止。
    pub termination: ICPTermination,
}
