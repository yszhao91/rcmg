//! 有限种子发现的报告；不提供全局无交或全部分支证明。
use super::{SurfaceSurfaceIntersection, SurfaceTraceTermination};
use alloc::vec::Vec;
use rcmg_core::FloatScalar;

/// 两端有独立终止原因的有序局部交线。
#[derive(Debug, Clone)]
pub struct SurfaceBranch<T: FloatScalar> {
    /// 从负向端点至种子再至正向端点，参数与点一一对应。
    pub intersection: SurfaceSurfaceIntersection<T>,
    /// 曲线起端的终止原因。
    pub start: SurfaceTraceTermination,
    /// 曲线末端的终止原因。
    pub end: SurfaceTraceTermination,
}
/// 显式搜索预算；容差和步长为调用者空间单位。
#[derive(Debug, Clone, Copy)]
pub struct SurfaceSearchOptions<T: FloatScalar> {
    /// 每张曲面每个参数轴含端点的样本数，至少2。
    pub resolution: usize,
    /// 两张曲面总样本预算；最多131072，不能用饱和算术掩盖超额。
    pub sample_budget: usize,
    /// 局部精化次数上限；最多8192。
    pub seed_budget: usize,
    /// 保存的候选分支上限；最多256，不代表全局分支数。
    pub branch_budget: usize,
    /// 每个方向的点预算；每条分支最多2倍此数减1，最多65536。
    pub points_per_direction: usize,
    /// 原曲面之间的三维残差容差。
    pub tolerance: T,
    /// 显式世界步长；None由采样包围范围/分辨率推导，非曲率误差证书。
    pub step_length: Option<T>,
}
impl<T: FloatScalar> SurfaceSearchOptions<T> {
    /// 有限且保守的默认工作预算；不保证种子覆盖所有分支。
    pub fn new(tolerance: T) -> Self {
        Self {
            resolution: 12,
            sample_budget: 4096,
            seed_budget: 64,
            branch_budget: 8,
            points_per_direction: 256,
            tolerance,
            step_length: None,
        }
    }
}
/// 种子搜索为何停止。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceSearchTermination {
    /// 仅访问完本次有限采样配对；不等于几何全域完备。
    SeedScheduleExhausted,
    /// 未访问的候选仍存在，种子精化预算已用完。
    SeedBudget,
    /// 已保存到分支预算，未继续检查其余种子。
    BranchBudget,
}
/// 正则横截候选的发现报告；空曲线也不能当作无交证书。
#[derive(Debug, Clone)]
pub struct SurfaceSearchReport<T: FloatScalar> {
    /// 已核对原曲面残差、有序参数的候选分支；可能仍有重叠局部段。
    pub branches: Vec<SurfaceBranch<T>>,
    /// 本算法恒为false；不认证切触、重合、周期拓扑或全部交线分支。
    pub globally_complete: bool,
    /// 有限搜索的停止原因。
    pub termination: SurfaceSearchTermination,
    /// 实际尝试精化的种子数。
    pub seeds_attempted: usize,
    /// 局部欠秩次数；可能为相切、重合或参数退化，不能擅自细分为无交。
    pub singular_seeds: usize,
    /// 精化未收敛次数；不等价于未命中。
    pub non_converged_seeds: usize,
    /// 追踪中途失败的分支数；其已验局部段及错误仍保留。
    pub failed_traces: usize,
}
