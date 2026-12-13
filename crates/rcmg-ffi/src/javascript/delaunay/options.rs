use super::super::limits::count;
use rcmg_algo::delaunay2::{DelaunayBuildStrategy as Strategy, DelaunayOptions as Options};
use std::string::String;
use wasm_bindgen::prelude::*;

/// 实际构建策略；默认Hierarchy增量，非自动“最优”。
#[wasm_bindgen]
#[derive(Clone, Copy, Debug)]
pub enum DelaunayStrategy {
    /// 可在逐点之间检查预算的增量。
    Incremental,
    /// 主要轴排序，成本计入构建。
    AxisSorted,
    /// 成熟后端批处理，内部不可抢占。
    Bulk,
}
/// 所有计数原样接收JS Number，再检查整数与范围，不先静默转u32。
#[wasm_bindgen]
pub struct DelaunayOptions {
    /// 全部原身份数量上限。
    pub max_sources: f64,
    /// 不同几何位置数量上限。
    pub max_sites: f64,
    /// 高层工作项上限，不是指令/毫秒。
    pub max_work: f64,
    /// 删除旧站点的连接度超限时明确重建。
    pub max_local_star_degree: f64,
    /// 构建/重建实际策略。
    pub strategy: DelaunayStrategy,
}
#[wasm_bindgen]
impl DelaunayOptions {
    /// 与Algo同一默认容量/策略。
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let o = Options::default();
        Self {
            max_sources: o.max_sources as f64,
            max_sites: o.max_sites as f64,
            max_work: o.max_work as f64,
            max_local_star_degree: o.max_local_star_degree as f64,
            strategy: DelaunayStrategy::Incremental,
        }
    }
}
impl Default for DelaunayOptions {
    fn default() -> Self {
        Self::new()
    }
}
impl DelaunayOptions {
    pub(super) fn owner_options(&self) -> Result<Options, String> {
        Ok(Options {
            max_sources: count(self.max_sources)? as usize,
            max_sites: count(self.max_sites)? as usize,
            max_work: count(self.max_work)? as usize,
            max_local_star_degree: count(self.max_local_star_degree)? as usize,
            strategy: match self.strategy {
                DelaunayStrategy::Incremental => Strategy::Incremental,
                DelaunayStrategy::AxisSorted => Strategy::AxisSorted,
                DelaunayStrategy::Bulk => Strategy::Bulk,
            },
        })
    }
}
